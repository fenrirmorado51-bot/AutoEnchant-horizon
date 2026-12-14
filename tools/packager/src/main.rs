use horizon_mods::{manifest::{component_imports, componentize}, Manifest, Package};
use std::{env, fs, path::PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("packager: {error}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let core = PathBuf::from(args.next().ok_or("usage: packager <core.wasm> <output.hmod>")?);
    let output = PathBuf::from(args.next().ok_or("usage: packager <core.wasm> <output.hmod>")?);
    let manifest_text = fs::read_to_string("horizon-mod.toml").map_err(|e| e.to_string())?;
    let manifest = Manifest::parse(&manifest_text)?;
    let bytes = fs::read(&core).map_err(|e| format!("{}: {e}", core.display()))?;
    let component = componentize(&bytes)?;
    let imports = component_imports(&component)?;
    manifest.check_imports(imports.iter().map(String::as_str))?;
    let package = Package::write(&manifest_text, &component)?;
    let check_path = output.with_extension("check.hmod");
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&check_path, &package).map_err(|e| e.to_string())?;
    let checked = Package::read(&check_path)?;
    if checked.manifest.id != manifest.id || checked.wasm.is_none() {
        return Err("the resulting .hmod did not pass its round-trip check".into());
    }
    fs::rename(&check_path, &output).map_err(|e| e.to_string())?;
    println!("Built and checked {}", output.display());
    println!("Component imports: {}", imports.join(", "));
    Ok(())
}
