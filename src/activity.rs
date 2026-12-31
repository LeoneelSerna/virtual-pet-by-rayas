//! Lógica pura de acciones específicas (v1.5): tecleo, inactividad
//! de mouse y teclado,
//! mareo por sacudir el mouse y susto por clics seguidos.
//!
//! Privacidad: aquí solo llegan *instantes* (milisegundos) de
//! pulsaciones y clics. Nunca se guarda qué tecla fue ni ningún
//! contenido; el conteo vive en memoria y se descarta al salir de
//! la ventana de tiempo.

use std::collections::VecDeque;

/// Pulsaciones para considerar «mensaje de 4-5 palabras»
/// (~20 caracteres con espacios) dentro de la ventana.
pub const TYPE_THRESHOLD: usize = 20;
pub const TYPE_WINDOW_MS: u64 = 8_000;
/// Rayas sigue escribiendo este rato tras la última pulsación.
pub const TYPE_LINGER_MS: u64 = 3_500;

/// Acción del comportamiento aleatorio (decide_next). Escribir
/// y dormir NO están aquí a propósito (v1.5.3/v1.5.4): escribir
/// solo lo dispara el detector de tecleo y dormir solo el
/// temporizador de inactividad. Antes el azar elegía Write
/// (~14%) y Rayas se ponía a escribir sin que Leoneel tecleara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomAction {
    Walk,
    Run,
    Idle,
    Box,
}

pub fn random_action(roll: u32) -> RandomAction {
    match roll {
        0..=34 => RandomAction::Walk,
        35..=44 => RandomAction::Run,
        73..=85 => RandomAction::Box,
        // 45..=72 idle (antes parte era siesta aleatoria) y
        // 86..=99 idle (antes escribir aleatorio).
        _ => RandomAction::Idle,
    }
}

#[derive(Default)]
pub struct TypingTracker {
    presses: VecDeque<u64>,
    writing_until: u64,
}

impl TypingTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra una pulsación (solo el instante). Devuelve true si
    /// con esta se cruza el umbral y Rayas debe ponerse a escribir
    /// (o seguir escribiendo).
    pub fn note_press(&mut self, now_ms: u64) -> bool {
        self.presses.push_back(now_ms);
        while let Some(&t) = self.presses.front() {
            if now_ms.saturating_sub(t) > TYPE_WINDOW_MS {
                self.presses.pop_front();
            } else {
                break;
            }
        }
        if self.presses.len() >= TYPE_THRESHOLD || now_ms < self.writing_until {
            self.writing_until = now_ms + TYPE_LINGER_MS;
            true
        } else {
            false
        }
    }

    pub fn is_writing(&self, now_ms: u64) -> bool {
        now_ms < self.writing_until
    }

    pub fn reset(&mut self) {
        self.presses.clear();
        self.writing_until = 0;
    }
}

/// Temporizador de sueño por inactividad (v1.5.2, gracia de
/// arranque en v1.5.3): solo duerme si el mouse Y el teclado
/// llevan quietos el tiempo configurado. Cualquier
/// movimiento/clic de mouse o pulsación de teclado reinicia el
/// reloj y despierta. (En v1.5.0 el teclado no lo reiniciaba y
/// Rayas se dormía mientras Leoneel tecleaba sin llegar al
/// umbral de escribir.)
///
/// Gracia de arranque: el conteo nunca empieza antes de
/// `base_ms` (apertura del programa o reinicio explícito del
/// reloj). Aunque el último input del sistema sea de hace
/// horas, al abrir Rayas tiene el tiempo completo configurado
/// antes de poder dormirse por inactividad.
#[derive(Default)]
pub struct InputIdle {
    last_mouse_ms: u64,
    last_key_ms: u64,
    /// Piso del conteo: arranque / reinicio del reloj. La
    /// inactividad se mide desde lo más reciente entre la
    /// última actividad y este instante.
    base_ms: u64,
    started: bool,
    sleeping: bool,
}

impl InputIdle {
    /// `now_ms` es el instante de arranque en el reloj que use
    /// el llamador; la gracia completa corre desde ahí, sin
    /// importar cuánto llevara quieto el sistema antes de abrir.
    pub fn new(now_ms: u64) -> Self {
        Self {
            last_mouse_ms: now_ms,
            last_key_ms: now_ms,
            base_ms: now_ms,
            started: true,
            sleeping: false,
        }
    }

    /// Actividad de mouse (mover/clic). Devuelve true si estaba
    /// dormido y esto lo despertó.
    pub fn note_mouse(&mut self, now_ms: u64) -> bool {
        self.last_mouse_ms = now_ms;
        self.started = true;
        std::mem::replace(&mut self.sleeping, false)
    }

    /// Pulsación de teclado (cualquiera, solo el instante).
    /// Devuelve true si estaba dormido y esto lo despertó.
    pub fn note_key(&mut self, now_ms: u64) -> bool {
        self.last_key_ms = now_ms;
        self.started = true;
        std::mem::replace(&mut self.sleeping, false)
    }

    /// Reinicia ambos relojes (arranque, cambio de ajuste, fin de
    /// escribir): el conteo de inactividad arranca desde ahora.
    pub fn note_activity(&mut self, now_ms: u64) -> bool {
        self.last_mouse_ms = now_ms;
        self.last_key_ms = now_ms;
        self.base_ms = now_ms;
        self.started = true;
        std::mem::replace(&mut self.sleeping, false)
    }

    /// Milisegundos con AMBOS quietos: desde la actividad más
    /// reciente, sea de mouse o de teclado, y nunca desde antes
    /// del arranque/reinicio (`base_ms`): esa es la gracia que
    /// impide dormirse al abrir aunque el sistema llevara
    /// quieto mucho antes.
    pub fn idle_ms(&self, now_ms: u64) -> u64 {
        if self.started {
            let desde = self.last_mouse_ms.max(self.last_key_ms).max(self.base_ms);
            now_ms.saturating_sub(desde)
        } else {
            0
        }
    }

    pub fn is_sleeping(&self) -> bool {
        self.sleeping
    }

    /// ¿Toca dormirse? `blocked` cubre escribir, arrastrado,
    /// juego y modo enfoque: en esos casos nunca se duerme por
    /// inactividad.
    pub fn should_sleep(&self, now_ms: u64, idle_sleep_secs: u32, blocked: bool) -> bool {
        idle_sleep_secs > 0
            && !blocked
            && !self.sleeping
            && self.idle_ms(now_ms) >= idle_sleep_secs as u64 * 1000
    }

    /// Marca dormido si toca; devuelve true solo en la transición.
    pub fn try_sleep(&mut self, now_ms: u64, idle_sleep_secs: u32, blocked: bool) -> bool {
        if self.should_sleep(now_ms, idle_sleep_secs, blocked) {
            self.sleeping = true;
            true
        } else {
            false
        }
    }
}

/// Mareo: sacudir el mouse de un lado a otro muy rápido
/// (varios cambios de dirección con recorrido grande en poco tiempo).
pub const SHAKE_WINDOW_MS: u64 = 1_200;
pub const SHAKE_REVERSALS: usize = 4;
pub const SHAKE_DISTANCE_PX: i32 = 1_100;
pub const SHAKE_COOLDOWN_MS: u64 = 9_000;

#[derive(Default)]
pub struct MouseShake {
    last_x: Option<i32>,
    last_dir: i32,
    reversals: VecDeque<u64>,
    distance: VecDeque<(u64, i32)>,
    cooldown_until: u64,
}

impl MouseShake {
    pub fn new() -> Self {
        Self::default()
    }

    /// Muestra de posición del cursor. Devuelve true una sola vez
    /// cuando se detecta la sacudida (y entra en enfriamiento).
    pub fn note_pos(&mut self, now_ms: u64, x: i32) -> bool {
        let Some(prev) = self.last_x else {
            self.last_x = Some(x);
            return false;
        };
        let dx = x - prev;
        self.last_x = Some(x);
        if dx.abs() < 14 {
            return false; // temblor chico: no cuenta
        }
        let dir = dx.signum();
        if self.last_dir != 0 && dir != self.last_dir {
            self.reversals.push_back(now_ms);
        }
        self.last_dir = dir;
        self.distance.push_back((now_ms, dx.abs()));
        while matches!(self.reversals.front(), Some(&t) if now_ms.saturating_sub(t) > SHAKE_WINDOW_MS)
        {
            self.reversals.pop_front();
        }
        while matches!(self.distance.front(), Some(&(t, _)) if now_ms.saturating_sub(t) > SHAKE_WINDOW_MS)
        {
            self.distance.pop_front();
        }
        let total: i32 = self.distance.iter().map(|&(_, d)| d).sum();
        if now_ms >= self.cooldown_until
            && self.reversals.len() >= SHAKE_REVERSALS
            && total >= SHAKE_DISTANCE_PX
        {
            self.cooldown_until = now_ms + SHAKE_COOLDOWN_MS;
            self.reversals.clear();
            self.distance.clear();
            true
        } else {
            false
        }
    }
}

/// Susto: muchos clics muy seguidos.
pub const CLICK_SPAM_COUNT: usize = 6;
pub const CLICK_SPAM_WINDOW_MS: u64 = 2_000;
pub const CLICK_SPAM_COOLDOWN_MS: u64 = 7_000;

#[derive(Default)]
pub struct ClickSpam {
    clicks: VecDeque<u64>,
    cooldown_until: u64,
}

impl ClickSpam {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn note_click(&mut self, now_ms: u64) -> bool {
        self.clicks.push_back(now_ms);
        while matches!(self.clicks.front(), Some(&t) if now_ms.saturating_sub(t) > CLICK_SPAM_WINDOW_MS)
        {
            self.clicks.pop_front();
        }
        if now_ms >= self.cooldown_until && self.clicks.len() >= CLICK_SPAM_COUNT {
            self.cooldown_until = now_ms + CLICK_SPAM_COOLDOWN_MS;
            self.clicks.clear();
            true
        } else {
            false
        }
    }
}

/// Posición del globito de frase respecto a Rayas (v1.5.5).
/// Lógica pura para poder probarla: el globito SIEMPRE sigue a
/// Rayas (caminando, corriendo, trepando, cayendo, arrastrado),
/// sin salirse del área útil y con la colita apuntando a él.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BubblePos {
    pub x: i32,
    pub y: i32,
    /// true si va debajo de Rayas (no cabía arriba).
    pub below: bool,
    /// x de la colita dentro del globito.
    pub tail_x: i32,
}

/// `work` = (left, top, right, bottom) del área útil.
pub fn bubble_position(
    rayas_x: i32,
    rayas_y: i32,
    size: i32,
    bubble_w: i32,
    bubble_h: i32,
    work: (i32, i32, i32, i32),
) -> BubblePos {
    let (left, top, right, bottom) = work;
    let cx = rayas_x + size / 2;
    let bx = (cx - bubble_w / 2).clamp(left + 4, (right - bubble_w - 4).max(left + 4));
    let above_y = rayas_y - bubble_h - 6;
    let below_y = rayas_y + size + 6;
    let fits_above = above_y >= top + 4;
    let fits_below = below_y + bubble_h <= bottom - 4;
    let below = if fits_above {
        false
    } else if fits_below {
        true
    } else {
        // No cabe entero de ningún lado: el lado con más espacio.
        (bottom - below_y) > (rayas_y - top)
    };
    let by =
        if below { below_y } else { above_y }.clamp(top + 4, (bottom - bubble_h - 4).max(top + 4));
    let tail_x = (cx - bx).clamp(30, (bubble_w - 30).max(30));
    BubblePos {
        x: bx,
        y: by,
        below,
        tail_x,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mensaje_de_4_5_palabras_dispara_escribir() {
        let mut t = TypingTracker::new();
        // 19 pulsaciones: todavía no (mensaje corto).
        for i in 0..19 {
            assert!(!t.note_press(i * 200), "pulsación {i} no debía disparar");
        }
        // La 20 dentro de la ventana de 8 s: a escribir.
        assert!(t.note_press(19 * 200));
        assert!(t.is_writing(19 * 200 + TYPE_LINGER_MS - 1));
        assert!(!t.is_writing(19 * 200 + TYPE_LINGER_MS + 1));
    }

    #[test]
    fn tecleo_lento_y_espaciado_no_dispara() {
        let mut t = TypingTracker::new();
        // Una tecla cada 2 s: nunca junta 20 en 8 s.
        for i in 0..40 {
            assert!(!t.note_press(i * 2_000));
        }
        assert!(!t.is_writing(80_000));
    }

    #[test]
    fn seguir_tecleando_extiende_el_escribir() {
        let mut t = TypingTracker::new();
        for i in 0..20 {
            t.note_press(i * 100);
        }
        let fin = 1_900 + TYPE_LINGER_MS;
        // Una tecla más antes de que se acabe: se extiende aunque
        // ya salieron pulsaciones viejas de la ventana.
        assert!(t.note_press(fin - 500));
        assert!(t.is_writing(fin + 2_000));
        assert!(!t.is_writing(fin - 500 + TYPE_LINGER_MS + 1));
    }

    #[test]
    fn sin_tecleo_nunca_escribe_por_azar() {
        // Ningún roll del comportamiento aleatorio es escribir
        // (ni dormir): sin tecleo, Rayas no escribe.
        for roll in 0..100 {
            assert!(matches!(
                random_action(roll),
                RandomAction::Walk | RandomAction::Run | RandomAction::Idle | RandomAction::Box
            ));
        }
        // Y el detector tampoco: 19 pulsaciones no disparan.
        let mut t = TypingTracker::new();
        for i in 0..19 {
            assert!(!t.note_press(i * 100));
        }
        assert!(!t.is_writing(1_900));
    }

    #[test]
    fn dormir_tras_1_min_con_mouse_y_teclado_quietos() {
        let mut m = InputIdle::new(0);
        // 59 s con ambos quietos: aún no. 60 s: a dormir.
        assert!(!m.should_sleep(59_000, 60, false));
        assert!(m.try_sleep(60_000, 60, false));
        assert!(m.is_sleeping());
        // No repite la transición ya dormido.
        assert!(!m.try_sleep(120_000, 60, false));
        // «Nunca» (0) jamás duerme.
        let mut n = InputIdle::new(0);
        assert!(!n.should_sleep(9_999_999, 0, false));
    }

    #[test]
    fn teclear_reinicia_el_reloj_aunque_no_llegue_a_escribir() {
        // El bug de v1.5.0: teclear sin cruzar el umbral de
        // escribir no reiniciaba y se dormía «cuando no debería».
        let mut m = InputIdle::new(0);
        m.note_key(50_000); // una tecla suelta a los 50 s
        assert!(!m.should_sleep(60_000, 60, false));
        assert!(!m.should_sleep(109_000, 60, false));
        assert!(m.should_sleep(110_000, 60, false));
        // Tecleo seguido: nunca junta 60 s de inactividad.
        let mut t = InputIdle::new(0);
        for i in 1..=20 {
            t.note_key(i * 30_000);
            assert!(!t.should_sleep(i * 30_000 + 59_000, 60, false));
        }
    }

    #[test]
    fn mover_el_mouse_reinicia_el_reloj() {
        let mut m = InputIdle::new(0);
        m.note_mouse(50_000);
        assert!(!m.should_sleep(60_000, 60, false));
        assert!(!m.should_sleep(109_000, 60, false));
        assert!(m.should_sleep(110_000, 60, false));
        // Lo que manda es la actividad más reciente de las dos:
        // tecla a los 100 s y mouse a los 130 s => duerme a 190 s.
        m.note_key(100_000);
        m.note_mouse(130_000);
        assert!(!m.should_sleep(189_000, 60, false));
        assert!(m.should_sleep(190_000, 60, false));
    }

    #[test]
    fn despierta_con_tecla_y_con_mouse() {
        let mut m = InputIdle::new(0);
        assert!(m.try_sleep(60_000, 60, false));
        // Una tecla lo despierta y reinicia el conteo.
        assert!(m.note_key(70_000));
        assert!(!m.is_sleeping());
        assert!(!m.should_sleep(129_000, 60, false));
        assert!(m.try_sleep(130_000, 60, false));
        // Mover el mouse también lo despierta.
        assert!(m.note_mouse(200_000));
        assert!(!m.is_sleeping());
        assert!(!m.should_sleep(259_000, 60, false));
        assert!(m.should_sleep(260_000, 60, false));
        // Actividad sin estar dormido no reporta despertar.
        assert!(!m.note_key(261_000));
        assert!(!m.note_mouse(262_000));
    }

    #[test]
    fn no_se_duerme_escribiendo_jugando_arrastrado_ni_en_enfoque() {
        // `blocked` cubre escribir/arrastrado/juego/enfoque.
        let mut m = InputIdle::new(0);
        assert!(!m.should_sleep(600_000, 60, true));
        assert!(!m.try_sleep(600_000, 60, true));
        assert!(!m.is_sleeping());
        // Al desbloquear, si ambos siguen quietos, sí duerme.
        assert!(m.try_sleep(600_000, 60, false));
    }

    #[test]
    fn arranque_con_ultimo_input_viejo_no_duerme_hasta_cumplir_la_gracia() {
        // v1.5.3: «lo acabo de abrir y ya se durmio». El reloj
        // del llamador puede venir grande (uptime/epoch) y el
        // último input del sistema ser de hace horas: eso no
        // cuenta. Al abrir, el conteo arranca de cero y Rayas
        // tiene el minuto completo antes de dormirse.
        let arranque = 86_400_000u64; // reloj ya muy avanzado
        let mut m = InputIdle::new(arranque);
        assert_eq!(m.idle_ms(arranque), 0);
        assert!(!m.should_sleep(arranque, 60, false));
        assert!(!m.should_sleep(arranque + 1_000, 60, false));
        assert!(!m.should_sleep(arranque + 59_999, 60, false));
        assert!(m.try_sleep(arranque + 60_000, 60, false));
        // Reiniciar el reloj (cambio de estilo/configuración,
        // despertar externo) también da la gracia completa.
        assert!(m.note_activity(arranque + 3_600_000));
        assert!(!m.is_sleeping());
        assert!(!m.should_sleep(arranque + 3_600_000 + 59_999, 60, false));
        assert!(m.should_sleep(arranque + 3_600_000 + 60_000, 60, false));
    }

    #[test]
    fn sacudir_el_mouse_marea_una_vez() {
        let mut s = MouseShake::new();
        let mut t = 0u64;
        let mut mareo = false;
        // Vaivén ancho y rápido: 300 px cada 90 ms.
        for i in 0..12 {
            let x = if i % 2 == 0 { 200 } else { 500 };
            mareo |= s.note_pos(t, x);
            t += 90;
        }
        assert!(mareo);
        // En enfriamiento no repite al instante.
        let mut otra = false;
        for i in 0..12 {
            let x = if i % 2 == 0 { 200 } else { 500 };
            otra |= s.note_pos(t, x);
            t += 90;
        }
        assert!(!otra);
    }

    #[test]
    fn mover_el_mouse_normal_no_marea() {
        let mut s = MouseShake::new();
        // Recorrido tranquilo en una dirección.
        for i in 0..30 {
            assert!(!s.note_pos(i * 50, 100 + i as i32 * 30));
        }
        // Vaivén chiquito (temblor) tampoco.
        let mut s2 = MouseShake::new();
        for i in 0..30 {
            assert!(!s2.note_pos(i * 40, if i % 2 == 0 { 500 } else { 508 }));
        }
    }

    #[test]
    fn clics_seguidos_asustan_una_vez() {
        let mut c = ClickSpam::new();
        for i in 0..5 {
            assert!(!c.note_click(i * 200));
        }
        assert!(c.note_click(1_000));
        // Enfriamiento: otra ráfaga inmediata no repite.
        for i in 0..8 {
            assert!(!c.note_click(1_200 + i * 100));
        }
        // Clics espaciados no asustan.
        let mut c2 = ClickSpam::new();
        for i in 0..10 {
            assert!(!c2.note_click(i * 900));
        }
    }

    // Área útil de Leoneel: 1920×1080 con la barra arriba.
    const WORK: (i32, i32, i32, i32) = (0, 30, 1920, 1050);

    #[test]
    fn globito_sigue_a_rayas_caminando() {
        // Caminando por el piso: el globito se mueve lo mismo que él.
        let a = bubble_position(600, 954, 96, 230, 64, WORK);
        let b = bubble_position(900, 954, 96, 230, 64, WORK);
        assert_eq!(b.x - a.x, 300);
        assert_eq!(a.y, b.y);
        assert!(!a.below);
        // Colita centrada sobre Rayas.
        assert_eq!(a.x + a.tail_x, 600 + 48);
        // Cayendo / arrastrado en vertical también lo sigue.
        let c = bubble_position(900, 400, 96, 230, 64, WORK);
        assert_eq!(c.y, 400 - 64 - 6);
        assert_eq!(c.x, b.x);
    }

    #[test]
    fn globito_en_bordes_se_corre_y_colita_apunta() {
        // Pegado al borde izquierdo trepando: no se sale y la
        // colita se corre hacia Rayas.
        let izq = bubble_position(0, 500, 96, 230, 64, WORK);
        assert_eq!(izq.x, WORK.0 + 4);
        assert_eq!(izq.tail_x, 48 - 4);
        // Pegado al derecho.
        let der = bubble_position(1920 - 96, 500, 96, 230, 64, WORK);
        assert_eq!(der.x + 230, WORK.2 - 4);
        assert_eq!(der.x + der.tail_x, 1920 - 48);
    }

    #[test]
    fn globito_se_voltea_abajo_si_no_cabe_arriba() {
        // Rayas pegado arriba (barra arriba): globito debajo.
        let arriba = bubble_position(900, 30, 96, 230, 64, WORK);
        assert!(arriba.below);
        assert_eq!(arriba.y, 30 + 96 + 6);
        // En el piso cabe arriba: no se voltea.
        let piso = bubble_position(900, 954, 96, 230, 64, WORK);
        assert!(!piso.below);
        assert!(piso.y + 64 <= 954);
    }

    #[test]
    fn globito_con_otro_tamano_de_rayas() {
        // Cambiar de tamaño con el globito visible: sigue centrado
        // y encima, sin salirse del área útil.
        for size in [96, 128, 192, 256, 320, 384] {
            let p = bubble_position(800, 1050 - size, size, 260, 70, WORK);
            assert_eq!(p.x + p.tail_x, 800 + size / 2, "size {size}");
            assert!(p.x >= WORK.0 + 4 && p.x + 260 <= WORK.2 - 4);
            assert!(p.y >= WORK.1 + 4 && p.y + 70 <= WORK.3 - 4);
        }
    }
}
