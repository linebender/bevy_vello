mod render;

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{self, Command},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, ensure};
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
    fs::create_dir_all(&args.export_dir).with_context(|| {
        format!(
            "could not create export directory {}",
            args.export_dir.display()
        )
    })?;
    ensure!(
        args.export_dir
            .canonicalize()
            .with_context(|| format!("could not resolve {}", args.export_dir.display()))?
            != references.canonicalize().with_context(|| format!(
                "could not resolve reference directory {}",
                references.display()
            ))?,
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
            eprintln!("render timed out after 90 seconds waiting for the capture");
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
    let mut changes = Vec::new();
    let mut errors = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let value = case.to_possible_value().unwrap();
        let name = value.get_name();
        println!("[{}/{}] Rendering {name}", index + 1, cases.len());
        match check_case(name, &args.export_dir, &references) {
            Ok(None) => println!("  passed"),
            Ok(Some(change)) => {
                println!("  changed");
                changes.push(change);
            }
            Err(error) => {
                println!("  failed");
                errors.push(format!("{name}: {error:#}"));
            }
        }
    }

    let passed = cases.len() - changes.len() - errors.len();
    println!(
        "Screenshot results — passed: {passed}, changed: {}, errors: {}.",
        changes.len(),
        errors.len()
    );
    if !changes.is_empty() {
        println!("Changed screenshots:\n{}", changes.join("\n"));
    }
    if !errors.is_empty() {
        println!("Screenshot errors:\n  {}", errors.join("\n  "));
    }
    ensure!(
        passed == cases.len(),
        "review the results above. CI uploads available images as the screenshot-diffs artifact."
    );
    Ok(())
}

fn check_case(name: &str, export: &Path, references: &Path) -> Result<Option<String>> {
    let actual = export.join(format!("{name}.png"));
    let diff = export.join(format!("{name}.diff.png"));
    let expected_copy = export.join(format!("{name}.expected.png"));
    for path in [&actual, &diff, &expected_copy] {
        match fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            result => {
                result.with_context(|| format!("could not remove old export {}", path.display()))?
            }
        }
    }

    let status =
        Command::new(std::env::current_exe().context("could not locate screenshot runner")?)
            .arg("--export-dir")
            .arg(export)
            .args([name, "--render-only"])
            .status()
            .context("could not launch the screenshot renderer")?;
    ensure!(
        status.success(),
        "renderer exited with {status} while capturing {}. See renderer output above",
        actual.display()
    );

    let reference = references.join(format!("{name}.png"));
    let expected = image::open(&reference)
        .with_context(|| format!("could not read reference {}", reference.display()))?
        .into_rgb8();
    let rendered = image::open(&actual)
        .with_context(|| format!("could not read capture {}", actual.display()))?
        .into_rgb8();
    let reason = if expected.dimensions() != rendered.dimensions() {
        format!(
            "expected {}×{}, rendered {}×{}",
            expected.width(),
            expected.height(),
            rendered.width(),
            rendered.height()
        )
    } else {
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
        if changed == 0 {
            return Ok(None);
        }
        mask.save(&diff)
            .with_context(|| format!("could not save pixel diff {}", diff.display()))?;
        format!(
            "{changed} pixels exceed the one-level RGB tolerance\n    Diff: {}",
            diff.display()
        )
    };
    fs::copy(&reference, &expected_copy).with_context(|| {
        format!(
            "could not copy {} to {}",
            reference.display(),
            expected_copy.display()
        )
    })?;
    Ok(Some(format!(
        "  {name}.png — {reason}\n    Reference: {}\n    Expected copy: {}\n    Generated: {}",
        reference.display(),
        expected_copy.display(),
        actual.display()
    )))
}
