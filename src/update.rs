//! Actualización automática (v1.2.0, decisión de Leoneel).
//!
//! Lógica pura y probable: comparación de versiones, lectura de la
//! release de GitHub, verificación SHA-256 del zip oficial y
//! extracción de SOLO el .exe. La red (WinHTTP) y el reemplazo del
//! ejecutable viven en `win.rs`; aquí no se toca Win32 ni la red.
//!
//! Reglas duras: solo se acepta el zip de la release oficial del
//! repo, con su SHA-256 publicado verificado antes de extraer, y
//! del zip solo sale `Virtual Pet - By Rayas.exe`. La guía no viaja
//! en el zip ni en la actualización (Leoneel, 2026-12-30).

use std::io::Read;

/// Versión instalada, la de Cargo.toml.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Nombre exacto del ejecutable dentro del zip de release.
pub const EXE_NAME: &str = "Virtual Pet - By Rayas.exe";

/// Límites sanos: el zip real pesa menos de 1 MB.
const MAX_ZIP_BYTES: usize = 32 * 1024 * 1024;
const MAX_EXE_BYTES: usize = 32 * 1024 * 1024;

/// Release oficial lista para actualizar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: (u32, u32, u32),
    pub tag: String,
    pub zip_name: String,
    pub zip_url: String,
    pub sha_url: String,
}

impl ReleaseInfo {
    pub fn version_label(&self) -> String {
        format!("v{}.{}.{}", self.version.0, self.version.1, self.version.2)
    }
}

/// Parsea "1.2.3" o "v1.2.3". Nada de sufijos raros.
pub fn parse_version(raw: &str) -> Option<(u32, u32, u32)> {
    let raw = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
    let mut parts = raw.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next()?.parse().ok()?;
    let patch: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(candidate: (u32, u32, u32), current: (u32, u32, u32)) -> bool {
    candidate > current
}

/// Extrae el valor de `"clave": "valor"` a partir de una posición.
/// Suficiente para la respuesta de GitHub sin meter un parser JSON:
/// solo leemos tag y nombres/URLs de assets, con validación dura.
fn json_string_after(json: &str, key: &str, from: usize) -> Option<(String, usize)> {
    let needle = format!("\"{key}\"");
    let at = json[from..].find(&needle)? + from + needle.len();
    let rest = json[at..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, json.len() - rest.len() + i + 1)),
            '\\' => match chars.next() {
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                Some((_, other)) => out.push(other),
                None => return None,
            },
            other => out.push(other),
        }
    }
    None
}

/// Lee la respuesta de `releases/latest` y devuelve la release solo
/// si es más nueva que la instalada y trae el zip oficial + su
/// `.sha256`, con URLs del propio repo. Si es la misma o más vieja,
/// `Ok(None)`. Cualquier cosa rara es error claro, nunca se adivina.
pub fn parse_latest_release(
    json: &str,
    current: (u32, u32, u32),
) -> Result<Option<ReleaseInfo>, String> {
    let (tag, _) = json_string_after(json, "tag_name", 0)
        .ok_or_else(|| "GitHub no devolvió la versión de la release.".to_string())?;
    let version = parse_version(&tag)
        .ok_or_else(|| format!("La etiqueta de la release no es una versión válida: {tag}"))?;
    if !is_newer(version, current) {
        return Ok(None);
    }
    let zip_name = format!(
        "Virtual-Pet-By-Rayas-v{}.{}.{}.zip",
        version.0, version.1, version.2
    );
    let sha_name = format!("{zip_name}.sha256");
    let mut zip_url = None;
    let mut sha_url = None;
    let mut pos = 0usize;
    while let Some((name, after)) = json_string_after(json, "name", pos) {
        pos = after;
        if name != zip_name && name != sha_name {
            continue;
        }
        // La URL de descarga del mismo asset va después de su nombre.
        if let Some((url, _)) = json_string_after(json, "browser_download_url", after) {
            if name == zip_name {
                zip_url = Some(url);
            } else {
                sha_url = Some(url);
            }
        }
    }
    let zip_url = zip_url.ok_or_else(|| "La release nueva no trae el zip esperado.".to_string())?;
    let sha_url =
        sha_url.ok_or_else(|| "La release nueva no trae el SHA-256 del zip.".to_string())?;
    // Solo URLs de descarga del repo oficial, nada de otros sitios.
    let prefix = "https://github.com/LeoneelSerna/virtual-pet-by-rayas/releases/download/";
    if !zip_url.starts_with(prefix) || !sha_url.starts_with(prefix) {
        return Err("La release apunta fuera del repositorio oficial; no actualizo.".to_string());
    }
    Ok(Some(ReleaseInfo {
        version,
        tag,
        zip_name,
        zip_url,
        sha_url,
    }))
}

/// Lee el archivo `.sha256` publicado ("<hash>  <zip>") y devuelve
/// el hash en minúsculas, verificando que nombre el zip esperado.
pub fn parse_sha256_file(text: &str, zip_name: &str) -> Result<String, String> {
    let mut parts = text.split_whitespace();
    let hash = parts
        .next()
        .ok_or_else(|| "El archivo SHA-256 de la release está vacío.".to_string())?
        .to_ascii_lowercase();
    if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("El SHA-256 publicado no tiene formato válido.".to_string());
    }
    if let Some(named) = parts.next() {
        let named = named.trim_start_matches('*');
        if named != zip_name {
            return Err("El SHA-256 publicado es de otro archivo; no actualizo.".to_string());
        }
    }
    Ok(hash)
}

/// SHA-256 en hex minúscula. Implementación propia y probada con
/// vectores conocidos para no sumar otra dependencia solo para esto.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn u16le(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*data.get(at)?, *data.get(at + 1)?]))
}
fn u32le(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *data.get(at)?,
        *data.get(at + 1)?,
        *data.get(at + 2)?,
        *data.get(at + 3)?,
    ]))
}

/// Extrae SOLO `Virtual Pet - By Rayas.exe` del zip de la release.
/// Lee el directorio central, exige una sola entrada con ese nombre
/// exacto (sin rutas) y soporta guardado sin comprimir y DEFLATE,
/// que es lo que produce Compress-Archive en la release.
pub fn extract_exe_from_zip(zip: &[u8]) -> Result<Vec<u8>, String> {
    if zip.len() > MAX_ZIP_BYTES {
        return Err("El zip de la actualización es demasiado grande; no actualizo.".to_string());
    }
    // Fin del directorio central (EOCD), buscado desde el final.
    let mut eocd = None;
    if zip.len() >= 22 {
        for at in (0..=zip.len() - 22).rev() {
            if u32le(zip, at) == Some(0x0605_4b50) {
                eocd = Some(at);
                break;
            }
        }
    }
    let eocd = eocd.ok_or_else(|| "El archivo bajado no es un zip válido.".to_string())?;
    let count = u16le(zip, eocd + 10).unwrap_or(0) as usize;
    let mut at = u32le(zip, eocd + 16).unwrap_or(0) as usize;
    let mut found: Option<(u16, usize, usize, usize)> = None; // método, offset local, comp, sin comp
    for _ in 0..count {
        if u32le(zip, at) != Some(0x0201_4b50) {
            return Err("El zip de la actualización viene dañado.".to_string());
        }
        let method = u16le(zip, at + 10).unwrap_or(0);
        let comp = u32le(zip, at + 20).unwrap_or(0) as usize;
        let uncomp = u32le(zip, at + 24).unwrap_or(0) as usize;
        let name_len = u16le(zip, at + 28).unwrap_or(0) as usize;
        let extra_len = u16le(zip, at + 30).unwrap_or(0) as usize;
        let comment_len = u16le(zip, at + 32).unwrap_or(0) as usize;
        let local_at = u32le(zip, at + 42).unwrap_or(0) as usize;
        let name = zip
            .get(at + 46..at + 46 + name_len)
            .ok_or_else(|| "El zip de la actualización viene dañado.".to_string())?;
        if name == EXE_NAME.as_bytes() {
            if found.is_some() {
                return Err("El zip trae el .exe repetido; no actualizo.".to_string());
            }
            found = Some((method, local_at, comp, uncomp));
        }
        at += 46 + name_len + extra_len + comment_len;
    }
    let (method, local_at, comp, uncomp) =
        found.ok_or_else(|| "El zip de la actualización no trae el .exe.".to_string())?;
    if uncomp == 0 || uncomp > MAX_EXE_BYTES || comp > MAX_ZIP_BYTES {
        return Err("El .exe de la actualización tiene un tamaño raro; no actualizo.".to_string());
    }
    if u32le(zip, local_at) != Some(0x0403_4b50) {
        return Err("El zip de la actualización viene dañado.".to_string());
    }
    let name_len = u16le(zip, local_at + 26).unwrap_or(0) as usize;
    let extra_len = u16le(zip, local_at + 28).unwrap_or(0) as usize;
    let data_at = local_at + 30 + name_len + extra_len;
    let payload = zip
        .get(data_at..data_at + comp)
        .ok_or_else(|| "El zip de la actualización viene dañado.".to_string())?;
    let exe = match method {
        0 => payload.to_vec(),
        8 => {
            let mut out = Vec::with_capacity(uncomp);
            let mut decoder = flate2::read::DeflateDecoder::new(payload);
            decoder
                .by_ref()
                .take((MAX_EXE_BYTES + 1) as u64)
                .read_to_end(&mut out)
                .map_err(|_| "No pude descomprimir el .exe de la actualización.".to_string())?;
            out
        }
        _ => return Err("El zip usa una compresión que no reconozco; no actualizo.".to_string()),
    };
    if exe.len() != uncomp || exe.len() < 2 || &exe[0..2] != b"MZ" {
        return Err("Lo extraído no parece el programa; no actualizo.".to_string());
    }
    Ok(exe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn versiones_comparadas() {
        assert_eq!(parse_version("v1.2.0"), Some((1, 2, 0)));
        assert_eq!(parse_version("1.10.3"), Some((1, 10, 3)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert_eq!(parse_version("v1.2.x"), None);
        assert!(is_newer((1, 2, 0), (1, 1, 2)));
        assert!(is_newer((2, 0, 0), (1, 9, 9)));
        assert!(!is_newer((1, 1, 2), (1, 1, 2)));
        assert!(!is_newer((1, 1, 1), (1, 1, 2)));
        assert!(parse_version(CURRENT_VERSION).is_some());
    }

    fn release_json(tag: &str) -> String {
        format!(
            r#"{{"tag_name": "{tag}", "name": "Virtual Pet", "assets": [
              {{"name": "Virtual-Pet-By-Rayas-{tag}.zip", "browser_download_url": "https://github.com/LeoneelSerna/virtual-pet-by-rayas/releases/download/{tag}/Virtual-Pet-By-Rayas-{tag}.zip"}},
              {{"name": "Virtual-Pet-By-Rayas-{tag}.zip.sha256", "browser_download_url": "https://github.com/LeoneelSerna/virtual-pet-by-rayas/releases/download/{tag}/Virtual-Pet-By-Rayas-{tag}.zip.sha256"}}
            ]}}"#
        )
    }

    #[test]
    fn release_nueva_leida() {
        let info = parse_latest_release(&release_json("v9.9.9"), (1, 2, 0))
            .unwrap()
            .unwrap();
        assert_eq!(info.version, (9, 9, 9));
        assert_eq!(info.zip_name, "Virtual-Pet-By-Rayas-v9.9.9.zip");
        assert!(info.zip_url.ends_with(".zip"));
        assert!(info.sha_url.ends_with(".zip.sha256"));
        // Misma o más vieja: nada que actualizar.
        assert_eq!(
            parse_latest_release(&release_json("v1.2.0"), (1, 2, 0)).unwrap(),
            None
        );
        assert_eq!(
            parse_latest_release(&release_json("v1.1.2"), (1, 2, 0)).unwrap(),
            None
        );
    }

    #[test]
    fn release_rara_rechazada() {
        // URL fuera del repo oficial.
        let json = release_json("v9.9.9").replace(
            "https://github.com/LeoneelSerna/virtual-pet-by-rayas",
            "https://ejemplo.com/otro",
        );
        assert!(parse_latest_release(&json, (1, 2, 0)).is_err());
        // Sin asset sha256.
        let json = r#"{"tag_name":"v9.9.9","assets":[{"name":"Virtual-Pet-By-Rayas-v9.9.9.zip","browser_download_url":"https://github.com/LeoneelSerna/virtual-pet-by-rayas/releases/download/v9.9.9/Virtual-Pet-By-Rayas-v9.9.9.zip"}]}"#;
        assert!(parse_latest_release(json, (1, 2, 0)).is_err());
        assert!(parse_latest_release("{}", (1, 2, 0)).is_err());
    }

    #[test]
    fn sha256_vectores_conocidos() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn archivo_sha256_leido() {
        let h = "a".repeat(64);
        assert_eq!(
            parse_sha256_file(
                &format!("{h}  Virtual-Pet-By-Rayas-v1.2.0.zip\n"),
                "Virtual-Pet-By-Rayas-v1.2.0.zip"
            )
            .unwrap(),
            h
        );
        assert!(
            parse_sha256_file(&format!("{h}  otro.zip"), "Virtual-Pet-By-Rayas-v1.2.0.zip")
                .is_err()
        );
        assert!(parse_sha256_file("xyz", "a.zip").is_err());
        assert!(parse_sha256_file("", "a.zip").is_err());
    }

    /// Arma un zip mínimo de una entrada para probar la extracción.
    fn make_zip(name: &str, payload: &[u8], deflate: bool) -> Vec<u8> {
        let (method, data): (u16, Vec<u8>) = if deflate {
            let mut enc =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            enc.write_all(payload).unwrap();
            (8, enc.finish().unwrap())
        } else {
            (0, payload.to_vec())
        };
        let mut zip = Vec::new();
        let local_at = 0u32;
        zip.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&method.to_le_bytes());
        zip.extend_from_slice(&[0u8; 8]); // hora/fecha/crc (no se usa)
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name.as_bytes());
        zip.extend_from_slice(&data);
        let central_at = zip.len() as u32;
        zip.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        zip.extend_from_slice(&[0u8; 6]);
        zip.extend_from_slice(&method.to_le_bytes());
        zip.extend_from_slice(&[0u8; 8]);
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&[0u8; 12]);
        zip.extend_from_slice(&local_at.to_le_bytes());
        zip.extend_from_slice(name.as_bytes());
        let central_len = zip.len() as u32 - central_at;
        zip.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        zip.extend_from_slice(&[0u8; 4]);
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&central_len.to_le_bytes());
        zip.extend_from_slice(&central_at.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip
    }

    #[test]
    fn extrae_solo_el_exe() {
        let exe: Vec<u8> = b"MZ".iter().copied().chain(vec![7u8; 5000]).collect();
        for deflate in [false, true] {
            let zip = make_zip(EXE_NAME, &exe, deflate);
            assert_eq!(extract_exe_from_zip(&zip).unwrap(), exe);
        }
        // Otro nombre o ruta con carpeta: no se extrae nada.
        assert!(extract_exe_from_zip(&make_zip("guia.html", &exe, false)).is_err());
        assert!(
            extract_exe_from_zip(&make_zip("../Virtual Pet - By Rayas.exe", &exe, false)).is_err()
        );
        // Sin cabecera MZ no es el programa.
        assert!(
            extract_exe_from_zip(&make_zip(EXE_NAME, b"hola mundo, no soy exe", false)).is_err()
        );
        assert!(extract_exe_from_zip(b"no soy zip").is_err());
    }
}
