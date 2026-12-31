use std::path::PathBuf;
use std::process::Command;

/// Compila los recursos del .exe: icono, manifest y VERSIONINFO
/// (metadatos de versión; ayudan a que Windows/Defender identifique
/// el binario sin firmar, decisión doc 01/05). Sin hojas embebidas:
/// esta versión no trae mascota por defecto, la plantilla la sube
/// el usuario en el asistente.
fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=assets/rayas.ico");
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_else(|_| "target".into()));
    // En Windows nativo (GitHub Actions / PC con Visual Studio) el
    // compilador de recursos es rc.exe y produce un .res; cruzando
    // desde Linux se usa windres y produce un .o COFF.
    let host = std::env::var("HOST").unwrap_or_default();
    if host.contains("windows") {
        let out = out_dir.join("app_res.res");
        let out_str = out.to_string_lossy().into_owned();
        let status = Command::new("rc.exe")
            .args(["/nologo", &format!("/fo{out_str}"), "app.rc"])
            .status();
        if let Ok(s) = status {
            if s.success() && out.exists() {
                println!("cargo:rustc-link-arg={out_str}");
                return;
            }
        }
        // Sin recursos el .exe pierde icono, manifest y VERSIONINFO
        // (identidad que piden Windows/Defender y SignPath): mejor
        // fallar el build que publicar un binario pelón.
        panic!("No se pudo compilar app.rc con rc.exe: revisa que el entorno MSVC esté activo");
    }
    let out = out_dir.join("app_res.o");
    let out_str = out.to_string_lossy().into_owned();
    for tool in [
        "x86_64-w64-mingw32-windres",
        "llvm-windres",
        "llvm-windres-23",
        "windres",
    ] {
        let status = Command::new(tool)
            .args(["app.rc", "-O", "coff", "-o", &out_str])
            .status();
        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={out_str}");
                return;
            }
        }
    }
    println!("cargo:warning=No se encontró windres/llvm-windres: el .exe quedará SIN icono");
}
