use screencapturekit::prelude::*;

pub fn test() -> Result<(), Box<dyn std::error::Error>> {
    let content = SCShareableContent::get()?;
    let layer2 = content.applications();
    dbg!(&content);
    dbg!(&layer2);
    Ok(())
}
