fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=migrations");
    if let Err(error) = necrassrs_build::Builder::new("schema")
        .relay_connections(["IssueConnection"])
        .build()
    {
        match error {
            necrassrs_build::BuildError::Codegen(error) => {
                let mut report = String::new();
                miette::NarratableReportHandler::new().render_report(&mut report, &error)?;
                eprintln!("{report}");
            }
            error => eprintln!("{error}"),
        }
        std::process::exit(1);
    }
    Ok(())
}
