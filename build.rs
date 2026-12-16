use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/screenward.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }

    // Build an icon resource directly so source builds need no resource compiler.
    let ico = include_bytes!("assets/screenward.ico");
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut resources = Vec::new();
    let mut directory = ico[..6].to_vec();
    resource(&mut resources, 0, 0, &[]);
    for (index, entry) in ico[6..6 + 16 * usize::from(count)]
        .chunks_exact(16)
        .enumerate()
    {
        let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        let icon_id = index as u16 + 1;
        resource(&mut resources, 3, icon_id, &ico[offset..offset + size]);
        directory.extend_from_slice(&entry[..12]);
        directory.extend_from_slice(&icon_id.to_le_bytes());
    }
    resource(&mut resources, 14, 1, &directory);

    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("screenward.res");
    fs::write(&path, resources)?;
    println!("cargo:rustc-link-arg-bin=screenward={}", path.display());
    Ok(())
}

fn resource(output: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    output.extend_from_slice(&(data.len() as u32).to_le_bytes());
    output.extend_from_slice(&32u32.to_le_bytes());
    for value in [0xffff, kind, 0xffff, id] {
        output.extend_from_slice(&value.to_le_bytes());
    }
    output.extend_from_slice(&[0; 16]);
    output.extend_from_slice(data);
    output.resize(output.len().next_multiple_of(4), 0);
}
