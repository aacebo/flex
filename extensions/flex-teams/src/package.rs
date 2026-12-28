use std::io::Write;
use std::path::Path;

use flex_core::CoreError;

pub(crate) fn package(
    path: &str,
    bot: Option<&str>,
    name: Option<&str>,
    description: Option<&str>,
) -> Result<Vec<u8>, CoreError> {
    let path = Path::new(path);

    if path.extension().and_then(|value| value.to_str()) == Some("zip") {
        if bot.is_some() || name.is_some() || description.is_some() {
            return Err(CoreError::from_message(
                "Cannot override `bot`, `name`, or `description` when the Teams package is already a ZIP file",
            ));
        }

        return std::fs::read(path).map_err(CoreError::from_error);
    }

    let data = std::fs::read(path).map_err(CoreError::from_error)?;
    let mut manifest: serde_json::Value = serde_json::from_slice(&data)?;

    for (field, value) in [("name", name), ("description", description)] {
        if let Some(value) = value {
            let entry = manifest
                .get_mut(field)
                .and_then(serde_json::Value::as_object_mut)
                .ok_or_else(|| CoreError::from_message(format!("Teams manifest requires a `{field}` object")))?;
            entry.insert("short".into(), value.into());
        }
    }

    if let Some(bot) = bot {
        let bots = manifest
            .get_mut("bots")
            .and_then(serde_json::Value::as_array_mut)
            .ok_or_else(|| CoreError::from_message("Teams manifest must contain one bot when `bot` is supplied"))?;

        if bots.len() != 1 {
            return Err(CoreError::from_message(
                "Teams manifest must contain one bot when `bot` is supplied",
            ));
        }

        let entry = bots[0]
            .as_object_mut()
            .ok_or_else(|| CoreError::from_message("Teams manifest bot must be an object"))?;
        entry.insert("botId".into(), bot.into());
    }

    let icons = manifest
        .get("icons")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| CoreError::from_message("Teams manifest requires an `icons` object"))?;
    let mut files = vec![("manifest.json".to_string(), serde_json::to_vec(&manifest)?)];
    let directory = path.parent().unwrap_or_else(|| Path::new("."));

    for kind in ["color", "outline"] {
        let name = icons
            .get(kind)
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| CoreError::from_message(format!("Teams manifest requires `icons.{kind}`")))?;
        let icon = Path::new(name);

        if icon.components().count() != 1 || icon.file_name().and_then(|value| value.to_str()) != Some(name) {
            return Err(CoreError::from_message(format!("Teams icon `{name}` must be a file name")));
        }

        if !files.iter().any(|(existing, _)| existing == name) {
            files.push((
                name.to_string(),
                std::fs::read(directory.join(icon)).map_err(CoreError::from_error)?,
            ));
        }
    }

    archive(&files)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;

    for byte in data {
        crc ^= u32::from(*byte);

        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & (0u32.wrapping_sub(crc & 1)));
        }
    }

    !crc
}

fn archive(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, CoreError> {
    let mut output = Vec::new();
    let mut central = Vec::new();

    for (name, data) in files {
        let name = name.as_bytes();
        let name_len = u16::try_from(name.len()).map_err(CoreError::from_error)?;
        let size = u32::try_from(data.len()).map_err(CoreError::from_error)?;
        let offset = u32::try_from(output.len()).map_err(CoreError::from_error)?;
        let crc = crc32(data);

        output.write_all(&0x04034b50u32.to_le_bytes())?;
        output.write_all(&20u16.to_le_bytes())?;
        output.write_all(&0x800u16.to_le_bytes())?;
        output.write_all(&0u16.to_le_bytes())?;
        output.write_all(&0u16.to_le_bytes())?;
        output.write_all(&0x21u16.to_le_bytes())?;
        output.write_all(&crc.to_le_bytes())?;
        output.write_all(&size.to_le_bytes())?;
        output.write_all(&size.to_le_bytes())?;
        output.write_all(&name_len.to_le_bytes())?;
        output.write_all(&0u16.to_le_bytes())?;
        output.write_all(name)?;
        output.write_all(data)?;

        central.write_all(&0x02014b50u32.to_le_bytes())?;
        central.write_all(&20u16.to_le_bytes())?;
        central.write_all(&20u16.to_le_bytes())?;
        central.write_all(&0x800u16.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0x21u16.to_le_bytes())?;
        central.write_all(&crc.to_le_bytes())?;
        central.write_all(&size.to_le_bytes())?;
        central.write_all(&size.to_le_bytes())?;
        central.write_all(&name_len.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0u16.to_le_bytes())?;
        central.write_all(&0u32.to_le_bytes())?;
        central.write_all(&offset.to_le_bytes())?;
        central.write_all(name)?;
    }

    let offset = u32::try_from(output.len()).map_err(CoreError::from_error)?;
    let central_len = u32::try_from(central.len()).map_err(CoreError::from_error)?;
    let count = u16::try_from(files.len()).map_err(CoreError::from_error)?;
    output.write_all(&central)?;
    output.write_all(&0x06054b50u32.to_le_bytes())?;
    output.write_all(&0u16.to_le_bytes())?;
    output.write_all(&0u16.to_le_bytes())?;
    output.write_all(&count.to_le_bytes())?;
    output.write_all(&count.to_le_bytes())?;
    output.write_all(&central_len.to_le_bytes())?;
    output.write_all(&offset.to_le_bytes())?;
    output.write_all(&0u16.to_le_bytes())?;

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_an_archive_readable_by_standard_zip_tools() {
        let files = vec![
            ("manifest.json".into(), b"{\"name\":\"test\"}".to_vec()),
            ("color.png".into(), vec![1, 2, 3]),
        ];
        let bytes = archive(&files).unwrap();
        let path = std::env::temp_dir().join(format!("flex-teams-package-{}.zip", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        let check = std::process::Command::new("python3")
            .args(["-c", "import sys, zipfile; z=zipfile.ZipFile(sys.argv[1]); assert z.testzip() is None; assert z.read('manifest.json') == b'{\"name\":\"test\"}'; assert z.read('color.png') == bytes([1,2,3])"])
            .arg(&path)
            .output();
        let _ = std::fs::remove_file(path);

        if let Ok(check) = check {
            assert!(check.status.success(), "{}", String::from_utf8_lossy(&check.stderr));
        }
    }

    #[test]
    fn rejects_manifest_without_required_icons() {
        let path = std::env::temp_dir().join(format!("flex-teams-manifest-{}.json", std::process::id()));
        std::fs::write(&path, b"{}").unwrap();
        let result = package(path.to_str().unwrap(), None, None, None);
        let _ = std::fs::remove_file(path);

        assert!(result.unwrap_err().to_string().contains("icons"));
    }
}
