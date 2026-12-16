use crate::schema::OutputPaths;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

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

    // Verify Autodesk FBX file exists, is non-empty, and has valid FBX header
    let fbx_path = Path::new(&paths.glb_path).with_extension("fbx");
    let fbx_meta = fs::metadata(&fbx_path)
        .map_err(|_| format!("Missing exported FBX file at '{}'", fbx_path.display()))?;
    if fbx_meta.len() < 256 {
        return Err(format!("Exported FBX file '{}' is empty/corrupt", fbx_path.display()));
    }
    let mut fbx_file = File::open(&fbx_path).map_err(|e| e.to_string())?;
    let mut fbx_header = [0u8; 32];
    let n = fbx_file.read(&mut fbx_header).map_err(|e| e.to_string())?;
    let head_slice = &fbx_header[..n];
    let valid_fbx = head_slice.windows(11).any(|w| w == b"Kaydara FBX")
        || head_slice.starts_with(b"; FBX");
    if !valid_fbx {
        return Err(format!(
            "Invalid FBX header: {:?}",
            String::from_utf8_lossy(head_slice)
        ));
    }

    Ok(())
}