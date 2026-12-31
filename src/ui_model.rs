//! Modelo visual y de interacción de Virtual Pet - By Rayas.
//!
//! Lógica pura (sin Win32) para que la paleta, la validación del
//! asistente y la organización del menú se puedan probar con
//! `cargo test` en cualquier sistema. La definición completa vive
//! en `docs/02-diseno.md`; si cambia un color, cambia en ambos.

/// Color RGB de la paleta (ver docs/02-diseno.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// COLORREF de Win32 (0x00BBGGRR).
    pub const fn colorref(self) -> u32 {
        (self.0 as u32) | ((self.1 as u32) << 8) | ((self.2 as u32) << 16)
    }
    /// Luminancia relativa WCAG (0..1), para medir contraste en pruebas.
    #[allow(dead_code)]
    pub fn luminance(self) -> f64 {
        fn canal(v: u8) -> f64 {
            let c = v as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * canal(self.0) + 0.7152 * canal(self.1) + 0.0722 * canal(self.2)
    }
    /// Razón de contraste WCAG contra otro color (1..21), en pruebas.
    #[allow(dead_code)]
    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Paleta propia: crema cálido + azul mezclilla (guiño a la chamarra
/// de Rayas) + ámbar. Pensada para leerse sobre cualquier fondo.
pub mod palette {
    use super::Rgb;
    pub const FONDO: Rgb = Rgb(0xFF, 0xF7, 0xE8); // crema
    pub const SUPERFICIE: Rgb = Rgb(0xFF, 0xFF, 0xFF); // blanco
    pub const TINTA: Rgb = Rgb(0x1F, 0x24, 0x30); // texto principal
    pub const TINTA_SUAVE: Rgb = Rgb(0x4B, 0x55, 0x68); // texto secundario
    pub const ACENTO: Rgb = Rgb(0x24, 0x56, 0xA6); // azul mezclilla
    pub const ACENTO_OSCURO: Rgb = Rgb(0x17, 0x3A, 0x73); // encabezados/borde globito
    pub const AMBAR: Rgb = Rgb(0xA3, 0x5F, 0x00); // acento cálido (AA sobre crema)
    pub const EXITO: Rgb = Rgb(0x14, 0x6B, 0x45);
    pub const ERROR: Rgb = Rgb(0xB4, 0x23, 0x18);
    pub const BORDE: Rgb = Rgb(0xD8, 0xDE, 0xE9);
    pub const AJEDREZ_A: Rgb = Rgb(0xF3, 0xEC, 0xDD);
    pub const AJEDREZ_B: Rgb = Rgb(0xDF, 0xD5, 0xC2);
}

/// Paleta resuelta según el tema de Windows: las ventanas siguen el
/// modo oscuro del sistema (decisión de Leoneel, 2026-12-30, doc 02)
/// con la variante oscura de la misma paleta crema/mezclilla/ámbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub fondo: Rgb,
    pub superficie: Rgb,
    pub tinta: Rgb,
    pub tinta_suave: Rgb,
    pub acento: Rgb,
    pub acento_oscuro: Rgb,
    pub ambar: Rgb,
    pub exito: Rgb,
    pub error: Rgb,
    pub borde: Rgb,
    pub ajedrez_a: Rgb,
    pub ajedrez_b: Rgb,
    pub oscuro: bool,
}

pub const PALETTE_LIGHT: Palette = Palette {
    fondo: palette::FONDO,
    superficie: palette::SUPERFICIE,
    tinta: palette::TINTA,
    tinta_suave: palette::TINTA_SUAVE,
    acento: palette::ACENTO,
    acento_oscuro: palette::ACENTO_OSCURO,
    ambar: palette::AMBAR,
    exito: palette::EXITO,
    error: palette::ERROR,
    borde: palette::BORDE,
    ajedrez_a: palette::AJEDREZ_A,
    ajedrez_b: palette::AJEDREZ_B,
    oscuro: false,
};

/// Variante oscura: fondo tinta azulado, texto crema, mezclilla y
/// ámbar aclarados para mantener contraste WCAG AA (4.5:1).
pub const PALETTE_DARK: Palette = Palette {
    fondo: Rgb(0x1B, 0x1E, 0x26),
    superficie: Rgb(0x26, 0x2A, 0x35),
    tinta: Rgb(0xF5, 0xEF, 0xE2),
    tinta_suave: Rgb(0xC3, 0xC9, 0xD6),
    acento: Rgb(0x7F, 0xA8, 0xE0),
    acento_oscuro: Rgb(0x12, 0x2A, 0x52),
    ambar: Rgb(0xE8, 0xA3, 0x3D),
    exito: Rgb(0x5F, 0xC9, 0x8F),
    error: Rgb(0xFF, 0x8A, 0x7A),
    borde: Rgb(0x3A, 0x40, 0x4E),
    ajedrez_a: Rgb(0x2A, 0x2E, 0x38),
    ajedrez_b: Rgb(0x1F, 0x23, 0x2D),
    oscuro: true,
};

pub fn palette_for(dark: bool) -> Palette {
    if dark {
        PALETTE_DARK
    } else {
        PALETTE_LIGHT
    }
}

/// Pasos del asistente. El paso 4 (vista previa) solo existe tras
/// subir una plantilla; el progreso cuenta 5 hitos en total.
pub const WIZARD_TOTAL: u8 = 5;

pub fn wizard_progress_label(step: u8) -> String {
    format!(
        "Paso {} de {}",
        step.min(WIZARD_TOTAL - 1) + 1,
        WIZARD_TOTAL
    )
}

/// Geometría de ventanas con fila de botones abajo: devuelve
/// (y de los botones, alto disponible para el contenido).
/// El contenido termina siempre 14 px antes de los botones, para
/// que el prompt o la vista previa nunca los tapen (falla v1.1.0
/// reportada por Leoneel en Windows real, pasos 4 y 5).
pub fn bottom_buttons_layout(client_h: i32, content_y: i32, btn_h: i32) -> (i32, i32) {
    let btn_y = client_h - 20 - btn_h;
    let content_h = (btn_y - 14 - content_y).max(80);
    (btn_y, content_h)
}

/// Normaliza un nombre: recorta, colapsa espacios y limita el largo
/// para que quepa en globitos y menús.
pub fn normalize_name(raw: &str) -> String {
    raw.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(40)
        .collect()
}

/// Validación amable de cada paso capturable (0, 1 y 2).
/// `None` = puede seguir; `Some(msg)` = mensaje junto al campo,
/// sin culpar al usuario y diciendo cómo corregirlo.
pub fn wizard_field_error(step: u8, value: &str) -> Option<&'static str> {
    let v = value.trim();
    match step {
        0 if v.is_empty() => Some("Escribe cómo quieres que te llame tu mascota para seguir."),
        1 if v.is_empty() => Some("Ponle un nombre a tu mascota para seguir."),
        2 if v.is_empty() => {
            Some("Describe a tu mascota: con eso se genera su prompt. Aunque sea una línea.")
        }
        2 if v.chars().count() < 12 => {
            Some("Un poquito más de detalle ayuda mucho: qué es, colores, ropa o accesorios.")
        }
        _ => None,
    }
}

/// Validación de la fecha de una temática personalizada.
pub fn custom_theme_error(name: &str, day: u32, month: u32) -> Option<&'static str> {
    if name.trim().is_empty() {
        return Some("Ponle nombre a la temática, por ejemplo «Mi cumpleaños».");
    }
    let max_day = match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return Some("El mes va del 1 al 12. Ejemplo: día 15, mes 8."),
    };
    if day == 0 || day > max_day {
        return Some("Ese día no existe en ese mes. Revisa la fecha y vuelve a intentar.");
    }
    None
}

/// Organización del menú de clic derecho: grupos compactos en el
/// nivel principal. `win.rs` construye el menú siguiendo este orden;
/// la prueba de abajo garantiza que ningún grupo se pase de tamaño
/// ni que una función quede duplicada entre grupos.
#[allow(dead_code)] // contrato probado; win.rs sigue este orden
pub const MENU_GROUPS: &[(&str, &[&str])] = &[
    (
        "Mascota",
        &[
            "llamar",
            "esconder_mostrar",
            "plantilla_base",
            "cambiar_plantilla",
            "copiar_prompt",
            "rehacer_mascota",
        ],
    ),
    (
        "Estilos y temáticas",
        &[
            "ventana_tematicas",
            "tematicas_automaticas",
            "elegir_estilo",
            "borrar_estilo",
        ],
    ),
    (
        "Herramientas",
        &[
            "pomodoro",
            "recordatorios",
            "nota_rapida",
            "abrir_notas",
            "agua",
            "lanzador",
            "enfoque",
            "juego",
            "estadisticas",
        ],
    ),
    (
        "Ajustes",
        &[
            "tamano",
            "modo_mouse",
            "velocidad",
            "dormir_inactividad",
            "escribir_al_teclear",
            "reacciones_mouse",
            "globitos",
            "frases",
            "estirarse",
            "animaciones_extra",
            "subirse_ventana",
            "soniditos",
            "arranque_windows",
            "atravesar_clics",
            "actualizaciones",
            "carpeta_ajustes",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::palette::*;
    use super::*;

    #[test]
    fn paleta_con_contraste_legible() {
        // WCAG AA para texto normal: 4.5:1.
        assert!(TINTA.contrast(FONDO) >= 4.5);
        assert!(TINTA.contrast(SUPERFICIE) >= 4.5);
        assert!(TINTA_SUAVE.contrast(FONDO) >= 4.5);
        assert!(SUPERFICIE.contrast(ACENTO_OSCURO) >= 4.5);
        assert!(SUPERFICIE.contrast(ACENTO) >= 4.5);
        assert!(ERROR.contrast(FONDO) >= 4.5);
        assert!(EXITO.contrast(FONDO) >= 4.5);
        assert!(AMBAR.contrast(FONDO) >= 4.5);
    }

    #[test]
    fn paleta_oscura_con_contraste_legible() {
        let p = PALETTE_DARK;
        for fondo in [p.fondo, p.superficie] {
            assert!(p.tinta.contrast(fondo) >= 4.5);
            assert!(p.tinta_suave.contrast(fondo) >= 4.5);
            assert!(p.acento.contrast(fondo) >= 4.5);
            assert!(p.ambar.contrast(fondo) >= 4.5);
            assert!(p.exito.contrast(fondo) >= 4.5);
            assert!(p.error.contrast(fondo) >= 4.5);
        }
        // Encabezado oscuro con texto blanco en ambos temas.
        assert!(SUPERFICIE.contrast(p.acento_oscuro) >= 4.5);
        assert!(palette_for(true).oscuro);
        assert!(!palette_for(false).oscuro);
    }

    #[test]
    fn colorref_es_bgr() {
        assert_eq!(Rgb(0x11, 0x22, 0x33).colorref(), 0x0033_2211);
    }

    #[test]
    fn progreso_del_asistente() {
        assert_eq!(wizard_progress_label(0), "Paso 1 de 5");
        assert_eq!(wizard_progress_label(3), "Paso 4 de 5");
        assert_eq!(wizard_progress_label(4), "Paso 5 de 5");
        assert_eq!(wizard_progress_label(9), "Paso 5 de 5");
    }

    #[test]
    fn nombres_normalizados() {
        assert_eq!(normalize_name("  Leoneel   Serna "), "Leoneel Serna");
        assert_eq!(normalize_name(""), "");
        assert_eq!(normalize_name(&"a".repeat(80)).chars().count(), 40);
    }

    #[test]
    fn contenido_no_tapa_botones() {
        // Asistente 640x664 y vista previa: con cualquier alto de
        // cliente razonable, el contenido acaba antes que los botones.
        for ch in [500, 560, 600, 633, 664, 720, 900] {
            let (btn_y, content_h) = bottom_buttons_layout(ch, 152, 36);
            assert!(152 + content_h <= btn_y - 14, "ch={ch}");
            assert!(btn_y + 36 <= ch - 20, "ch={ch}");
        }
    }

    #[test]
    fn validacion_amable_del_asistente() {
        assert!(wizard_field_error(0, "  ").is_some());
        assert!(wizard_field_error(0, "Leoneel").is_none());
        assert!(wizard_field_error(1, "").is_some());
        assert!(wizard_field_error(1, "Rayas").is_none());
        assert!(wizard_field_error(2, "").is_some());
        assert!(wizard_field_error(2, "un gato").is_some());
        assert!(wizard_field_error(2, "un ajolote rosa con sombrero").is_none());
        assert!(wizard_field_error(3, "").is_none());
    }

    #[test]
    fn fecha_personalizada_valida() {
        assert!(custom_theme_error("", 15, 8).is_some());
        assert!(custom_theme_error("Cumple", 15, 8).is_none());
        assert!(custom_theme_error("Cumple", 29, 2).is_none());
        assert!(custom_theme_error("Cumple", 30, 2).is_some());
        assert!(custom_theme_error("Cumple", 31, 4).is_some());
        assert!(custom_theme_error("Cumple", 1, 13).is_some());
        assert!(custom_theme_error("Cumple", 0, 1).is_some());
    }

    #[test]
    fn menu_compacto_y_sin_duplicados() {
        assert_eq!(MENU_GROUPS.len(), 4);
        let mut seen = std::collections::HashSet::new();
        for (group, items) in MENU_GROUPS {
            assert!(!items.is_empty(), "grupo vacío: {group}");
            assert!(items.len() <= 16, "grupo demasiado grande: {group}");
            for item in *items {
                assert!(seen.insert(*item), "función duplicada: {item}");
            }
        }
    }
}
