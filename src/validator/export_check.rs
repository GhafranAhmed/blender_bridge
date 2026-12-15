use crate::schema::OutputPaths;
use std::fs::{self, File};
use std::io::Read;

pub fn validate_exports(paths: &OutputPaths) -> Result<(), String> {
    for (label, path) in [
        ("GLB", &paths.glb_path),
        ("BLEND", &paths.blend_path),
        ("PREVIEW", &paths.preview_path),
    ] {
        let meta = fs::metadata(path)
            .map_err(|_| format!("Missing exported {} file at '{}'", label, path))?;
        if meta.len() < 128 {
            return Err(format!("Exported {} file '{}' is empty/corrupt", label, path));
        }
    }

    // Verify official glTF 2.0 binary magic header ("glTF")
    let mut f = File::open(&paths.glb_path).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic).map_err(|e| e.to_string())?;
    if &magic != b"glTF" {
        return Err("Invalid GLB binary header (expected 'glTF')".into());
    }
    Ok(())
}