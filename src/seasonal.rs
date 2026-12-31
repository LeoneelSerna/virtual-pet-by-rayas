//! Estilos de temporada automáticos (v1.6): lógica pura de fechas,
//! ventanas y de la máquina de estados «automático vs. elección
//! manual». Sin dependencias de Windows: se prueba con `cargo test`
//! en cualquier plataforma, igual que `activity.rs`.
//!
//! Reglas (pedidas por Leoneel):
//! - Cada fecha temática se activa en una ventana de **2 días antes,
//!   el día y 1 día después** (4 días). Día de Muertos es 1–2 nov,
//!   así que su ventana es 30 oct–3 nov (2 antes del 1, 1 después
//!   del 2).
//! - Si dos ventanas se solapan manda la **fecha más cercana**
//!   (distancia en días al día central; en Muertos, distancia al
//!   tramo 1–2 nov). En empate exacto manda el orden de la tabla
//!   [`THEMES`] (p. ej. si el Día del Padre cae 21 jun, gana Padre
//!   sobre Verano).
//! - El cambio de año se maneja evaluando también el año anterior y
//!   el siguiente: la ventana de Año Nuevo es 30 dic–2 ene.
//! - Si el usuario elige un estilo manual durante una ventana, su
//!   elección se respeta hasta salir de **esa** ventana (si entra
//!   otra fecha temática, p. ej. Halloween → Muertos, la nueva sí
//!   se activa) o hasta reactivar el interruptor «Estilos de
//!   temporada».

/// Fecha civil simple (año, mes 1–12, día 1–31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Date { year, month, day }
    }

    /// Días desde 1970-01-01 (algoritmo days_from_civil de
    /// Howard Hinnant). Sirve para restar fechas cruzando meses
    /// y años sin casos especiales.
    pub fn to_days(self) -> i64 {
        let y = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        } as i64;
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400; // [0, 399]
        let mp = ((self.month + 9) % 12) as i64; // mar=0 … feb=11
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Inversa de [`Date::to_days`].
    pub fn from_days(z: i64) -> Self {
        let z = z + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; // mar=0 … feb=11
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Date {
            year: (y + if month <= 2 { 1 } else { 0 }) as i32,
            month,
            day,
        }
    }

    pub fn add_days(self, n: i64) -> Self {
        Self::from_days(self.to_days() + n)
    }

    /// Días de `other` a `self` (positivo si `self` va después).
    pub fn days_since(self, other: Date) -> i64 {
        self.to_days() - other.to_days()
    }

    /// Día de la semana: 0 = domingo … 6 = sábado.
    /// (1970-01-01 fue jueves = 4.)
    pub fn weekday(self) -> u32 {
        (self.to_days() + 4).rem_euclid(7) as u32
    }
}

/// Una fecha temática con su hoja integrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Nombre de archivo esperado: `assets/tematicas/<slug>.png`.
    /// También es la clave en config si se elige a mano
    /// (`style=Rayas (temporada: <slug>)`).
    pub slug: &'static str,
    /// Nombre visible en el menú.
    pub name: &'static str,
    /// Frase del globito al activarse sola (se puede sobrescribir
    /// en frases.txt con `temporada_<slug con _>=...`).
    pub greeting: &'static str,
    /// (mes, día) del día central. En Muertos es el primer día
    /// del tramo y `span_days` vale 2.
    pub month: u32,
    pub day: u32,
    /// Días que dura la fecha misma (1 en todas, 2 en Muertos).
    pub span_days: i64,
    /// true solo en Día del Padre: tercer domingo de junio
    /// (`month`/`day` se ignoran).
    pub third_sunday_june: bool,
}

const fn theme(
    slug: &'static str,
    name: &'static str,
    greeting: &'static str,
    month: u32,
    day: u32,
) -> Theme {
    Theme {
        slug,
        name,
        greeting,
        month,
        day,
        span_days: 1,
        third_sunday_june: false,
    }
}

/// Las 16 fechas, en orden de calendario. El orden importa solo
/// como desempate cuando dos fechas están a la misma distancia.
pub const THEMES: &[Theme] = &[
    theme(
        "ano-nuevo",
        "Año Nuevo",
        "¡Feliz Año Nuevo, {usuario}!",
        1,
        1,
    ),
    theme(
        "reyes",
        "Día de Reyes",
        "¡Feliz Día de Reyes, {usuario}!",
        1,
        6,
    ),
    theme(
        "san-valentin",
        "San Valentín",
        "Feliz San Valentín, {usuario}",
        2,
        14,
    ),
    theme(
        "san-patricio",
        "San Patricio",
        "¡Feliz San Patricio, {usuario}!",
        3,
        17,
    ),
    theme(
        "primavera",
        "Primavera",
        "¡Ya llegó la primavera, {usuario}!",
        3,
        20,
    ),
    theme(
        "dia-nino",
        "Día del Niño",
        "¡Feliz Día del Niño, {usuario}!",
        4,
        30,
    ),
    theme(
        "star-wars",
        "Star Wars (4 de mayo)",
        "Que la Fuerza te acompañe, {usuario}",
        5,
        4,
    ),
    theme(
        "dia-madres",
        "Día de las Madres",
        "¡Feliz Día de las Madres, {usuario}!",
        5,
        10,
    ),
    Theme {
        slug: "dia-padre",
        name: "Día del Padre",
        greeting: "¡Feliz Día del Padre, {usuario}!",
        month: 6,
        day: 1,
        span_days: 1,
        third_sunday_june: true,
    },
    theme("verano", "Verano", "¡Ya llegó el verano, {usuario}!", 6, 21),
    theme(
        "independencia-usa",
        "Independencia USA (4 de julio)",
        "¡Feliz 4 de julio, {usuario}!",
        7,
        4,
    ),
    theme(
        "independencia-mexico",
        "Independencia de México",
        "¡Viva México, {usuario}!",
        9,
        16,
    ),
    theme(
        "halloween",
        "Halloween",
        "¡Feliz Halloween, {usuario}!",
        10,
        31,
    ),
    Theme {
        slug: "dia-muertos",
        name: "Día de Muertos",
        greeting: "Feliz Día de Muertos, {usuario}",
        month: 11,
        day: 1,
        span_days: 2,
        third_sunday_june: false,
    },
    theme(
        "revolucion",
        "Revolución Mexicana",
        "¡Feliz Día de la Revolución, {usuario}!",
        11,
        20,
    ),
    theme("navidad", "Navidad", "¡Feliz Navidad, {usuario}!", 12, 25),
];

pub fn theme_by_slug(slug: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.slug == slug)
}

/// Temática creada por el usuario (Virtual Pet - By Rayas): nombre,
/// fecha y descripción extra para su prompt. Su hoja vive en
/// `tematicas/<slug>.png`, igual que las 16 fijas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomTheme {
    pub slug: String,
    pub name: String,
    pub month: u32,
    pub day: u32,
    pub extra: String,
}

/// Tema activo resuelto (fijo o personalizado), con datos propios
/// para que el controlador no dependa de referencias estáticas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeRef {
    pub slug: String,
    pub name: String,
    pub greeting: String,
}

impl From<&Theme> for ThemeRef {
    fn from(t: &Theme) -> Self {
        ThemeRef {
            slug: t.slug.to_string(),
            name: t.name.to_string(),
            greeting: t.greeting.to_string(),
        }
    }
}

/// Día del Padre: tercer domingo de junio del año dado.
pub fn fathers_day(year: i32) -> Date {
    let june1 = Date::new(year, 6, 1);
    // Primer domingo: si el 1 es domingo (0), es el mismo día.
    let first_sunday = june1.add_days(((7 - june1.weekday()) % 7) as i64);
    first_sunday.add_days(14)
}

impl Theme {
    /// Tramo central (primer día, último día) en un año dado.
    pub fn center_span(&self, year: i32) -> (Date, Date) {
        let start = if self.third_sunday_june {
            fathers_day(year)
        } else {
            Date::new(year, self.month, self.day)
        };
        (start, start.add_days(self.span_days - 1))
    }

    /// Ventana de activación en un año dado: 2 días antes del
    /// tramo central y 1 día después, inclusive en ambos bordes.
    pub fn window(&self, year: i32) -> (Date, Date) {
        let (start, end) = self.center_span(year);
        (start.add_days(-2), end.add_days(1))
    }

    /// Si `date` cae en la ventana de esta fecha (de algún año
    /// vecino), devuelve la distancia en días al tramo central
    /// (0 si es el día mismo). Si no cae, `None`.
    pub fn distance_if_in_window(&self, date: Date) -> Option<i64> {
        // Año anterior y siguiente: la ventana de Año Nuevo cruza
        // el cambio de año (30 dic–2 ene) y ninguna ventana pasa
        // de unos días, así que con ±1 año basta.
        for year in (date.year - 1)..=(date.year + 1) {
            let (win_start, win_end) = self.window(year);
            if date >= win_start && date <= win_end {
                let (start, end) = self.center_span(year);
                let dist = if date < start {
                    start.days_since(date)
                } else if date > end {
                    date.days_since(end)
                } else {
                    0
                };
                return Some(dist);
            }
        }
        None
    }
}

/// Fecha temática que toca en `date`, o `None` fuera de toda
/// ventana. En solape manda la distancia menor al día central;
/// en empate, el orden de [`THEMES`].
pub fn active_theme(date: Date) -> Option<&'static Theme> {
    let mut best: Option<(&'static Theme, i64)> = None;
    for t in THEMES {
        if let Some(dist) = t.distance_if_in_window(date) {
            // `<` estricto: el primero de la tabla gana el empate.
            if best.map_or(true, |(_, bd)| dist < bd) {
                best = Some((t, dist));
            }
        }
    }
    best.map(|(t, _)| t)
}

/// Como [`active_theme`], pero también considera las temáticas
/// personalizadas del usuario (misma ventana 2 antes / día / 1
/// después, misma regla de fecha más cercana; en empate exacto
/// manda la fija, porque se evalúa primero con `<` estricto).
pub fn active_theme_among(date: Date, customs: &[CustomTheme]) -> Option<ThemeRef> {
    let mut best: Option<(ThemeRef, i64)> = active_theme(date).map(|t| {
        let dist = t.distance_if_in_window(date).unwrap_or(0);
        (ThemeRef::from(t), dist)
    });
    for c in customs {
        let probe = Theme {
            slug: "",
            name: "",
            greeting: "",
            month: c.month,
            day: c.day,
            span_days: 1,
            third_sunday_june: false,
        };
        if let Some(dist) = probe.distance_if_in_window(date) {
            if best.as_ref().map_or(true, |(_, bd)| dist < *bd) {
                best = Some((
                    ThemeRef {
                        slug: c.slug.clone(),
                        name: c.name.clone(),
                        greeting: format!("¡Feliz {}, {{usuario}}!", c.name),
                    },
                    dist,
                ));
            }
        }
    }
    best.map(|(t, _)| t)
}

/// Qué debe hacer la app tras evaluar la fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeasonalAction {
    /// Nada que cambiar.
    None,
    /// Ponerse la hoja temática (con su frase de saludo).
    Apply(ThemeRef),
    /// Salió de la ventana: volver al estilo que traía el usuario.
    RestoreUserStyle,
}

/// Máquina de estados del automático de temporada. La app le pasa
/// la fecha de hoy y qué hojas están realmente embebidas en el
/// .exe (mientras falte una hoja, esa fecha simplemente no se
/// activa y Rayas se queda con el estilo del usuario).
#[derive(Debug, Clone)]
pub struct SeasonalController {
    enabled: bool,
    /// Tema que el automático tiene puesto ahora mismo.
    active: Option<String>,
    /// Tema cuya ventana el usuario pisó eligiendo un estilo a
    /// mano: no se reaplica hasta salir de esa ventana o hasta
    /// reactivar el interruptor.
    manual_suppressed_for: Option<String>,
}

impl SeasonalController {
    pub fn new(enabled: bool) -> Self {
        SeasonalController {
            enabled,
            active: None,
            manual_suppressed_for: None,
        }
    }

    /// Slug del tema que el automático tiene puesto, si hay uno.
    pub fn active_slug(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Evalúa la fecha de hoy. `sheet_available` dice si la hoja
    /// de un slug viene embebida en este .exe.
    pub fn evaluate(
        &mut self,
        today: Date,
        customs: &[CustomTheme],
        sheet_available: impl Fn(&str) -> bool,
    ) -> SeasonalAction {
        let desired = if self.enabled {
            active_theme_among(today, customs).filter(|t| sheet_available(&t.slug))
        } else {
            None
        };
        // La supresión por elección manual dura solo esa ventana:
        // si ya no toca ese tema (salió, o entró otra fecha), se
        // limpia sola.
        if let Some(suppressed) = &self.manual_suppressed_for {
            if desired.as_ref().map(|t| t.slug.as_str()) != Some(suppressed.as_str()) {
                self.manual_suppressed_for = None;
            }
        }
        if let Some(t) = desired {
            if self.manual_suppressed_for.as_deref() == Some(t.slug.as_str()) {
                return SeasonalAction::None; // manda la elección manual
            }
            if self.active.as_deref() == Some(t.slug.as_str()) {
                return SeasonalAction::None; // ya trae ese tema
            }
            self.active = Some(t.slug.clone());
            return SeasonalAction::Apply(t);
        }
        if self.active.is_some() {
            self.active = None;
            return SeasonalAction::RestoreUserStyle;
        }
        SeasonalAction::None
    }

    /// El usuario eligió un estilo a mano (guardado, original,
    /// clásico, anterior, temático manual o subió uno nuevo).
    /// Si estamos en una ventana, el automático se aparta hasta
    /// que esa ventana termine. La app ya puso el estilo elegido;
    /// esto solo registra la supresión.
    pub fn note_manual_choice(&mut self, today: Date, customs: &[CustomTheme]) {
        self.active = None;
        if let Some(t) = active_theme_among(today, customs) {
            self.manual_suppressed_for = Some(t.slug);
        }
    }

    /// Interruptor «Estilos de temporada». Al reactivarlo se
    /// olvida la elección manual que pisaba la ventana y el tema
    /// de hoy se aplica de inmediato; al apagarlo, si traía un
    /// tema puesto, vuelve el estilo del usuario.
    pub fn set_enabled(
        &mut self,
        on: bool,
        today: Date,
        customs: &[CustomTheme],
        sheet_available: impl Fn(&str) -> bool,
    ) -> SeasonalAction {
        self.enabled = on;
        if on {
            self.manual_suppressed_for = None;
        }
        self.evaluate(today, customs, sheet_available)
    }

    /// La hoja temática no se pudo cargar (archivo corrupto al
    /// embeber): se olvida el tema activo para que la app lo
    /// marque no disponible y no reintente cada revisión. La
    /// hoja en pantalla no cambió, así que no hay que restaurar.
    pub fn note_apply_failed(&mut self, slug: &str) {
        if self.active.as_deref() == Some(slug) {
            self.active = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u32, day: u32) -> Date {
        Date::new(year, month, day)
    }
    fn slug_on(year: i32, month: u32, day: u32) -> Option<&'static str> {
        active_theme(d(year, month, day)).map(|t| t.slug)
    }
    fn always(_: &str) -> bool {
        true
    }

    #[test]
    fn date_roundtrip_and_weekday() {
        // 1970-01-01 jueves; 2026-12-26 sábado; 2024-02-29 jueves.
        assert_eq!(d(1970, 1, 1).weekday(), 4);
        assert_eq!(d(2026, 12, 26).weekday(), 6);
        assert_eq!(d(2024, 2, 29).weekday(), 4);
        for date in [
            d(2025, 1, 1),
            d(2024, 2, 29),
            d(2026, 12, 31),
            d(2000, 3, 1),
        ] {
            assert_eq!(Date::from_days(date.to_days()), date);
        }
        assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
        assert_eq!(d(2027, 1, 1).add_days(-2), d(2026, 12, 30));
        assert_eq!(d(2024, 3, 1).add_days(-1), d(2024, 2, 29)); // bisiesto
        assert_eq!(d(2025, 3, 1).add_days(-1), d(2025, 2, 28));
    }

    #[test]
    fn fathers_day_third_sunday_of_june() {
        // Fechas conocidas del Día del Padre (tercer domingo de junio).
        assert_eq!(fathers_day(2023), d(2023, 6, 18));
        assert_eq!(fathers_day(2024), d(2024, 6, 16));
        assert_eq!(fathers_day(2025), d(2025, 6, 15));
        assert_eq!(fathers_day(2026), d(2026, 6, 21));
        assert_eq!(fathers_day(2027), d(2027, 6, 20));
        assert_eq!(fathers_day(2030), d(2030, 6, 16));
        for year in 2020..=2040 {
            let f = fathers_day(year);
            assert_eq!(f.weekday(), 0, "{year}: debe ser domingo");
            assert_eq!(f.month, 6);
            assert!((15..=21).contains(&f.day), "{year}: tercer domingo");
        }
    }

    #[test]
    fn window_edges_minus_two_plus_one() {
        // Navidad 25 dic: ventana 23–26 dic, bordes exactos.
        assert_eq!(slug_on(2026, 12, 22), None);
        assert_eq!(slug_on(2026, 12, 23), Some("navidad")); // -2
        assert_eq!(slug_on(2026, 12, 25), Some("navidad")); // día
        assert_eq!(slug_on(2026, 12, 26), Some("navidad")); // +1
        assert_eq!(slug_on(2026, 12, 27), None);
        // San Valentín 14 feb: 12–15 feb.
        assert_eq!(slug_on(2026, 2, 11), None);
        assert_eq!(slug_on(2026, 2, 12), Some("san-valentin"));
        assert_eq!(slug_on(2026, 2, 15), Some("san-valentin"));
        assert_eq!(slug_on(2026, 2, 16), None);
        // Día del Niño 30 abr: 28 abr–1 may; Star Wars 4 may: 2–5 may.
        assert_eq!(slug_on(2026, 4, 27), None);
        assert_eq!(slug_on(2026, 4, 28), Some("dia-nino"));
        assert_eq!(slug_on(2026, 5, 1), Some("dia-nino"));
        assert_eq!(slug_on(2026, 5, 2), Some("star-wars"));
        assert_eq!(slug_on(2026, 5, 5), Some("star-wars"));
        assert_eq!(slug_on(2026, 5, 6), None);
        // Madres 10 may: 8–11 may.
        assert_eq!(slug_on(2026, 5, 7), None);
        assert_eq!(slug_on(2026, 5, 8), Some("dia-madres"));
        assert_eq!(slug_on(2026, 5, 11), Some("dia-madres"));
        assert_eq!(slug_on(2026, 5, 12), None);
    }

    #[test]
    fn new_year_window_crosses_year() {
        // Año Nuevo 1 ene: ventana 30 dic–2 ene.
        assert_eq!(slug_on(2026, 12, 29), None);
        assert_eq!(slug_on(2026, 12, 30), Some("ano-nuevo"));
        assert_eq!(slug_on(2026, 12, 31), Some("ano-nuevo"));
        assert_eq!(slug_on(2027, 1, 1), Some("ano-nuevo"));
        assert_eq!(slug_on(2027, 1, 2), Some("ano-nuevo"));
        assert_eq!(slug_on(2027, 1, 3), None);
        // Reyes 6 ene: 4–7 ene, sin pisarse con Año Nuevo.
        assert_eq!(slug_on(2027, 1, 4), Some("reyes"));
        assert_eq!(slug_on(2027, 1, 7), Some("reyes"));
        assert_eq!(slug_on(2027, 1, 8), None);
    }

    #[test]
    fn halloween_muertos_overlap_nearest_wins() {
        // Halloween 31 oct (ventana 29 oct–1 nov) vs Muertos 1–2 nov
        // (ventana 30 oct–3 nov): manda la fecha más cercana.
        assert_eq!(slug_on(2026, 10, 28), None);
        assert_eq!(slug_on(2026, 10, 29), Some("halloween")); // solo Halloween (-2)
        assert_eq!(slug_on(2026, 10, 30), Some("halloween")); // dist 1 vs 2
        assert_eq!(slug_on(2026, 10, 31), Some("halloween")); // dist 0 vs 1
        assert_eq!(slug_on(2026, 11, 1), Some("dia-muertos")); // dist 1 vs 0
        assert_eq!(slug_on(2026, 11, 2), Some("dia-muertos")); // día central
        assert_eq!(slug_on(2026, 11, 3), Some("dia-muertos")); // +1 del 2
        assert_eq!(slug_on(2026, 11, 4), None);
        // Revolución 20 nov: 18–21 nov.
        assert_eq!(slug_on(2026, 11, 17), None);
        assert_eq!(slug_on(2026, 11, 18), Some("revolucion"));
        assert_eq!(slug_on(2026, 11, 21), Some("revolucion"));
        assert_eq!(slug_on(2026, 11, 22), None);
    }

    #[test]
    fn patricio_primavera_and_padre_verano_overlaps() {
        // San Patricio 17 mar (15–18) vs Primavera 20 mar (18–21):
        // el 18 manda Patricio (distancia 1 contra 2).
        assert_eq!(slug_on(2026, 3, 14), None);
        assert_eq!(slug_on(2026, 3, 15), Some("san-patricio"));
        assert_eq!(slug_on(2026, 3, 18), Some("san-patricio"));
        assert_eq!(slug_on(2026, 3, 19), Some("primavera"));
        assert_eq!(slug_on(2026, 3, 21), Some("primavera"));
        assert_eq!(slug_on(2026, 3, 22), None);
        // 2026: Padre = 21 jun = Verano. Empate exacto: gana el
        // orden de la tabla (Padre antes que Verano); al día
        // siguiente ya solo queda Verano en ventana.
        assert_eq!(slug_on(2026, 6, 18), None);
        assert_eq!(slug_on(2026, 6, 19), Some("dia-padre")); // dist 2 vs 2, empate
        assert_eq!(slug_on(2026, 6, 21), Some("dia-padre")); // dist 0 vs 0, empate
        assert_eq!(slug_on(2026, 6, 22), Some("dia-padre")); // dist 1 vs 1, empate
        assert_eq!(slug_on(2026, 6, 23), None); // ambas ventanas cerraron
    }

    #[test]
    fn remaining_fixed_dates() {
        assert_eq!(slug_on(2026, 7, 2), Some("independencia-usa"));
        assert_eq!(slug_on(2026, 7, 5), Some("independencia-usa"));
        assert_eq!(slug_on(2026, 7, 6), None);
        assert_eq!(slug_on(2026, 9, 14), Some("independencia-mexico"));
        assert_eq!(slug_on(2026, 9, 17), Some("independencia-mexico"));
        assert_eq!(slug_on(2026, 9, 18), None);
        // 2025: Padre 15 jun (13–16), Verano 21 jun (19–22), sin solape.
        assert_eq!(slug_on(2025, 6, 13), Some("dia-padre"));
        assert_eq!(slug_on(2025, 6, 16), Some("dia-padre"));
        assert_eq!(slug_on(2025, 6, 17), None);
        assert_eq!(slug_on(2025, 6, 19), Some("verano"));
        assert_eq!(slug_on(2025, 6, 22), Some("verano"));
        assert_eq!(slug_on(2025, 6, 23), None);
    }

    #[test]
    fn controller_applies_and_restores() {
        let mut c = SeasonalController::new(true);
        // Fuera de ventana: nada.
        assert_eq!(
            c.evaluate(d(2026, 12, 22), &[], always),
            SeasonalAction::None
        );
        // Entra la ventana de Navidad: se aplica una sola vez.
        assert_eq!(
            c.evaluate(d(2026, 12, 23), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("navidad").unwrap()))
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 25), &[], always),
            SeasonalAction::None
        );
        assert_eq!(c.active_slug(), Some("navidad"));
        // Sale de la ventana: vuelve el estilo del usuario.
        assert_eq!(
            c.evaluate(d(2026, 12, 27), &[], always),
            SeasonalAction::RestoreUserStyle
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 28), &[], always),
            SeasonalAction::None
        );
        assert_eq!(c.active_slug(), None);
    }

    #[test]
    fn controller_transitions_between_themes() {
        let mut c = SeasonalController::new(true);
        assert_eq!(
            c.evaluate(d(2026, 10, 31), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("halloween").unwrap()))
        );
        // Al día siguiente toca Muertos: cambio directo, sin restaurar.
        assert_eq!(
            c.evaluate(d(2026, 11, 1), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("dia-muertos").unwrap()))
        );
        assert_eq!(
            c.evaluate(d(2026, 11, 4), &[], always),
            SeasonalAction::RestoreUserStyle
        );
    }

    #[test]
    fn manual_choice_is_respected_until_window_ends() {
        let mut c = SeasonalController::new(true);
        assert_eq!(
            c.evaluate(d(2026, 12, 24), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("navidad").unwrap()))
        );
        // El usuario elige otro estilo a mano en plena ventana.
        c.note_manual_choice(d(2026, 12, 24), &[]);
        assert_eq!(c.active_slug(), None);
        // No se reaplica Navidad en lo que resta de la ventana…
        assert_eq!(
            c.evaluate(d(2026, 12, 25), &[], always),
            SeasonalAction::None
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 26), &[], always),
            SeasonalAction::None
        );
        // …ni se «restaura» nada al salir (ya trae su elección).
        assert_eq!(
            c.evaluate(d(2026, 12, 27), &[], always),
            SeasonalAction::None
        );
        // La siguiente ventana sí se activa sola.
        assert_eq!(
            c.evaluate(d(2026, 12, 30), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("ano-nuevo").unwrap()))
        );
    }

    #[test]
    fn manual_choice_yields_to_next_theme() {
        // Pisó Halloween a mano; al entrar Muertos (otra ventana)
        // el automático vuelve a mandar.
        let mut c = SeasonalController::new(true);
        c.evaluate(d(2026, 10, 31), &[], always);
        c.note_manual_choice(d(2026, 10, 31), &[]);
        assert_eq!(
            c.evaluate(d(2026, 10, 31), &[], always),
            SeasonalAction::None
        );
        assert_eq!(
            c.evaluate(d(2026, 11, 1), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("dia-muertos").unwrap()))
        );
    }

    #[test]
    fn toggle_off_restores_and_reactivate_reapplies() {
        let mut c = SeasonalController::new(true);
        c.evaluate(d(2026, 12, 25), &[], always);
        // Apagar el interruptor con tema puesto: vuelve el suyo.
        assert_eq!(
            c.set_enabled(false, d(2026, 12, 25), &[], always),
            SeasonalAction::RestoreUserStyle
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 26), &[], always),
            SeasonalAction::None
        );
        // Reactivar en la misma ventana: se aplica de inmediato.
        assert_eq!(
            c.set_enabled(true, d(2026, 12, 26), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("navidad").unwrap()))
        );
        // Elección manual + reactivar el interruptor: manda el tema.
        c.note_manual_choice(d(2026, 12, 26), &[]);
        assert_eq!(
            c.evaluate(d(2026, 12, 26), &[], always),
            SeasonalAction::None
        );
        assert_eq!(
            c.set_enabled(true, d(2026, 12, 26), &[], always),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("navidad").unwrap()))
        );
    }

    #[test]
    fn disabled_from_start_never_applies() {
        let mut c = SeasonalController::new(false);
        assert_eq!(
            c.evaluate(d(2026, 12, 25), &[], always),
            SeasonalAction::None
        );
        assert_eq!(c.active_slug(), None);
    }

    #[test]
    fn missing_sheet_skips_theme() {
        // Mientras la hoja no esté embebida, esa fecha no se activa
        // y no hay nada que restaurar al salir.
        let mut c = SeasonalController::new(true);
        let none_available = |_: &str| false;
        assert_eq!(
            c.evaluate(d(2026, 12, 25), &[], none_available),
            SeasonalAction::None
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 27), &[], none_available),
            SeasonalAction::None
        );
        // Si solo falta Navidad, Año Nuevo sí entra.
        let sin_navidad = |slug: &str| slug != "navidad";
        assert_eq!(
            c.evaluate(d(2026, 12, 25), &[], sin_navidad),
            SeasonalAction::None
        );
        assert_eq!(
            c.evaluate(d(2026, 12, 30), &[], sin_navidad),
            SeasonalAction::Apply(ThemeRef::from(theme_by_slug("ano-nuevo").unwrap()))
        );
    }

    #[test]
    fn all_sixteen_themes_present_and_unique() {
        assert_eq!(THEMES.len(), 16);
        let mut slugs: Vec<&str> = THEMES.iter().map(|t| t.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), 16);
        for slug in [
            "ano-nuevo",
            "reyes",
            "san-valentin",
            "san-patricio",
            "primavera",
            "dia-nino",
            "star-wars",
            "dia-madres",
            "dia-padre",
            "verano",
            "independencia-usa",
            "independencia-mexico",
            "halloween",
            "dia-muertos",
            "revolucion",
            "navidad",
        ] {
            assert!(theme_by_slug(slug).is_some(), "falta {slug}");
        }
    }
    #[test]
    fn tematica_personalizada_en_su_ventana() {
        let customs = vec![CustomTheme {
            slug: "cumple".into(),
            name: "Mi cumple".into(),
            month: 8,
            day: 15,
            extra: "gorro de fiesta".into(),
        }];
        // 2 antes, el día y 1 después; fuera de ventana no.
        assert_eq!(
            active_theme_among(d(2026, 8, 13), &customs).unwrap().slug,
            "cumple"
        );
        assert_eq!(
            active_theme_among(d(2026, 8, 15), &customs).unwrap().slug,
            "cumple"
        );
        assert_eq!(
            active_theme_among(d(2026, 8, 16), &customs).unwrap().slug,
            "cumple"
        );
        assert!(active_theme_among(d(2026, 8, 17), &customs).is_none());
        // Sin hoja subida (sheet_available=false) no se aplica.
        let mut c = SeasonalController::new(true);
        assert_eq!(
            c.evaluate(d(2026, 8, 15), &customs, |_| false),
            SeasonalAction::None
        );
        // Con hoja sí, y al salir restaura.
        match c.evaluate(d(2026, 8, 15), &customs, always) {
            SeasonalAction::Apply(t) => assert_eq!(t.slug, "cumple"),
            other => panic!("esperaba Apply, llegó {other:?}"),
        }
        assert_eq!(
            c.evaluate(d(2026, 8, 17), &customs, always),
            SeasonalAction::RestoreUserStyle
        );
    }
}
