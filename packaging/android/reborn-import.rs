// Appended to the importer crate root. Android supplies only filtered ZIP members.
fn import_private(home: &Path) -> Result<()> {
    let source = home.join("incoming");
    let cache = home.join("converting");
    let target = home.join("iav-cache");
    let mut names = Vec::new();
    for entry in fs::read_dir(&source)? {
        let name = entry?
            .file_name()
            .into_string()
            .map_err(|_| "invalid name")?;
        if name != "iav_data.amz"
            && (!(1..=9).contains(&name.len()) || !name.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err("unexpected ZIP member".into());
        }
        names.push(name);
    }
    let archives = groups(names)?;
    fs::create_dir(&cache)?;
    let blobs = subdir(&cache, "blobs")?;
    let amz = subdir(&cache, "amz")?;
    let mut files = Vec::new();
    for (key, parts) in archives {
        if matches!(key.as_str(), "0" | "999") {
            continue;
        }
        let mut data = Vec::new();
        for part in &parts {
            let path = source.join(part);
            if fs::metadata(&path)?.len() > 128 * 1024 * 1024 - data.len() as u64 {
                return Err("archive too large".into());
            }
            io::copy(&mut fs::File::open(&path)?, &mut data)?;
            fs::remove_file(path)?;
        }
        for (name, bytes) in extract_group(&key, parts.len() > 1, &data)? {
            if key == "iav_data.amz" {
                publish(&amz.join(name), &bytes)?;
            } else {
                let path = blobs.join(name);
                publish(&path, &bytes)?;
                files.push(path);
            }
        }
    }
    files.sort();
    convert(files, &cache, true)?;
    if fs::read_dir(cache.join("textures"))?.next().is_none()
        || !cache.join("tables/21_001.bin").is_file()
        || !amz.join("start.data").is_file()
    {
        return Err("missing client resources".into());
    }
    fs::rename(cache, target)?;
    Ok(())
}

#[no_mangle]
pub extern "system" fn Java_org_reborn_app_Launcher_importPrivate(_: *mut (), _: *mut ()) -> u8 {
    std::panic::catch_unwind(|| home("").and_then(|root| import_private(&root)))
        .is_ok_and(|result| result.is_ok()) as u8
}

#[test]
fn private_cache() {
    import_private(Path::new(&std::env::var_os("TEST_HOME").unwrap())).unwrap();
}
