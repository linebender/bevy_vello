mod camera_image;
mod render;

use std::{
    fs,
    path::PathBuf,
    process::{self, Command},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use clap::{ArgGroup, Parser, ValueEnum};

#[derive(Parser)]
#[command(about = "Render screenshot cases to PNG files",
    group(ArgGroup::new("selection").required(true).args(["case", "all"])))]
struct Args {
    /// Screenshot case to render.
    case: Option<Case>,
    /// Render every screenshot case.
    #[arg(long)]
    all: bool,
    /// Directory for generated PNG files.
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
    UiStack,
    UiStackDefault,
    LottieTiger,
    Scene,
    CameraImage,
    LayeredCube,
}

fn main() -> Result<()> {
    let args = Args::parse();
    fs::create_dir_all(&args.export_dir).with_context(|| {
        format!(
            "could not create export directory {}",
            args.export_dir.display()
        )
    })?;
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
    let runner = std::env::current_exe().context("could not locate screenshot runner")?;
    let mut failed = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let value = case.to_possible_value().unwrap();
        let name = value.get_name();
        println!("[{}/{}] Rendering {name}", index + 1, cases.len());
        let status = Command::new(&runner)
            .arg("--export-dir")
            .arg(&args.export_dir)
            .args([name, "--render-only"])
            .status()
            .with_context(|| format!("could not launch renderer for {name}"))?;
        if !status.success() {
            eprintln!("  {name} failed with {status}");
            failed.push(name.to_owned());
        }
    }
    ensure!(
        failed.is_empty(),
        "failed to generate: {}",
        failed.join(", ")
    );
    println!(
        "Wrote {} screenshot(s) to {}",
        cases.len(),
        args.export_dir.display()
    );
    Ok(())
}
