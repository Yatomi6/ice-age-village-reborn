// Appended to the client crate root in the temporary Android workspace.
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

// Override the prelude's AssetManager loader for private filesystem paths.
async fn load_image(path: &str) -> Result<Image, Box<dyn std::error::Error>> {
    Ok(Image::from_file_with_format(&std::fs::read(path)?, None)?)
}
