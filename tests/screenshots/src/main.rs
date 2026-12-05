mod render;

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{self, Command},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use clap::{ArgGroup, Parser, ValueEnum};
use image::{GrayImage, Luma};

#[derive(Parser)]
#[command(about = "Render screenshots and compare them with their checked-in references",
    group(ArgGroup::new("selection").required(true).args(["case", "all"])))]
struct Args {
    /// Screenshot case to check.
    case: Option<Case>,
    /// Check every screenshot case.
    #[arg(long)]
    all: bool,
    /// Directory for generated images and difference masks.
    #[arg(long, value_name = "DIR")]
    export_dir: PathBuf,
    // Each Bevy app runs in a fresh process with its own renderer.
    #[arg(long, hide = true, requires = "case")]
    render_only: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Case {
    TextDefault,
    TextCustom,
    TextStyled,
    SvgTiger,
    LottieTiger,
    Scene,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let references = Path::new(env!("CARGO_MANIFEST_DIR")).join("references");
    fs::create_dir_all(&args.export_dir)?;
    ensure!(
        args.export_dir.canonicalize()? != references.canonicalize()?,
        "choose an export directory separate from the checked-in references"
    );

    if args.render_only {
        let case = args
            .case
            .expect("clap requires a case for render-only mode");
        let name = case.to_possible_value().unwrap();
        let output = args.export_dir.join(format!("{}.png", name.get_name()));
        thread::spawn(|| {
            thread::sleep(Duration::from_secs(90));
            eprintln!("timed out waiting for screenshot");
            process::exit(1);
        });
        ensure!(render::run(case, output).is_success(), "renderer failed");
        return Ok(());
    }

    let cases = args
        .case
        .as_ref()
        .map(std::slice::from_ref)
        .unwrap_or_else(|| Case::value_variants());
    let mut failures = 0;
    for (index, case) in cases.iter().enumerate() {
        let value = case.to_possible_value().unwrap();
        let name = value.get_name();
        println!("[{}/{}] Rendering {name}", index + 1, cases.len());
        match check_case(name, &args.export_dir, &references) {
            Ok(()) => println!("  {name} passed"),
            Err(error) => {
                eprintln!("  {name} failed: {error:#}");
                failures += 1;
            }
        }
    }
    ensure!(
        failures == 0,
        "{failures} of {} screenshot checks failed",
        cases.len()
    );
    println!("Passed {0}/{0} screenshot checks.", cases.len());
    Ok(())
}

fn check_case(name: &str, export: &Path, references: &Path) -> Result<()> {
    let actual = export.join(format!("{name}.png"));
    let diff = export.join(format!("{name}.diff.png"));
    let expected_copy = export.join(format!("{name}.expected.png"));
    for path in [&actual, &diff, &expected_copy] {
        match fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            result => result?,
        }
    }

    let status = Command::new(std::env::current_exe()?)
        .arg("--export-dir")
        .arg(export)
        .args([name, "--render-only"])
        .status()?;
    ensure!(status.success(), "renderer exited with {status}");

    let reference = references.join(format!("{name}.png"));
    let expected = image::open(&reference)
        .with_context(|| reference.display().to_string())?
        .into_rgb8();
    let rendered = image::open(&actual)
        .with_context(|| actual.display().to_string())?
        .into_rgb8();
    if expected.dimensions() != rendered.dimensions() {
        fs::copy(reference, expected_copy)?;
        bail!(
            "expected {:?}, rendered {:?}",
            expected.dimensions(),
            rendered.dimensions()
        );
    }

    let mut changed = 0;
    let mask = GrayImage::from_fn(expected.width(), expected.height(), |x, y| {
        let a = expected.get_pixel(x, y);
        let b = rendered.get_pixel(x, y);
        if (0..3).any(|c| a[c].abs_diff(b[c]) > 1) {
            changed += 1;
            Luma([255])
        } else {
            Luma([0])
        }
    });
    if changed > 0 {
        mask.save(&diff)?;
        fs::copy(reference, expected_copy)?;
        bail!("{changed} pixels differ (see {})", diff.display());
    }
    Ok(())
}
