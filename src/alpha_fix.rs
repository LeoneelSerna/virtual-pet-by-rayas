//! Arreglo de blancos comidos por la transparencia (v1.6.1/v1.6.2).
//!
//! Causa: al quitar el fondo blanco de las hojas generadas se asignaba
//! alfa por distancia al blanco en TODA la imagen, asi que los blancos
//! crema del personaje (tenis, peluche, papel, panza, gorro) quedaban
//! semitransparentes y sobre fondo oscuro se veian grises o perdidos.
//!
//! Reglas de raiz:
//! - El fondo se quita solo por flood-fill desde los bordes, con umbral
//!   estricto de casi-blanco: nunca blancos internos encerrados por el
//!   contorno.
//! - El despill (suavizar el borde) toca solo la franja pegada al fondo
//!   y solo pixeles claros de baja saturacion, desmultiplicando el
//!   blanco en vez de bajar el alfa a ciegas.
//! - Hojas que ya vienen transparentes pero danadas por ese proceso
//!   (estilos guardados de versiones anteriores) se reparan al cargar:
//!   blanco interior lejos del fondo recupera alfa 255.
//! - v1.6.2: en la hoja de Navidad embebida (1024, celda 128) el
//!   peluche del gorro/trajes, el pompon, la barba/panza, los tenis
//!   y el humo viven en la banda de 1-2 px pegada al fondo: 20,967
//!   de 21,230 pixeles claros semitransparentes estan a <=2 px del
//!   fondo, asi que la reparacion solo-interior de v1.6.1 no los
//!   tocaba y a tamano 96 se veian lavados/perdidos. Ahora el
//!   detalle claro con alfa >= 64 recupera alfa 255 tambien en el
//!   borde, y el de alfa 32-63 se refuerza a 128: solo pixeles que
//!   ya existen, sin resucitar fondo ni crear caja blanca.

use image::RgbaImage;
use std::collections::VecDeque;

fn mn_mx(p: &[u8; 4]) -> (i32, i32) {
    let mn = p[0].min(p[1]).min(p[2]) as i32;
    let mx = p[0].max(p[1]).max(p[2]) as i32;
    (mn, mx)
}

/// Quita el fondo blanco conectado a los bordes, conservando los
/// blancos interiores del personaje.
pub fn remove_white_background(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    // Umbral estricto: fondo generado es blanco casi puro. Un umbral
    // flojo deja que el flood se meta por el contorno claro y se coma
    // tenis/peluche/papel que tocan el fondo.
    let near_white = |img: &RgbaImage, x: u32, y: u32| {
        let (mn, mx) = mn_mx(&img.get_pixel(x, y).0);
        mn > 240 && mx - mn < 14
    };
    let mut bg = vec![false; (w * h) as usize];
    let mut queue = VecDeque::new();
    for x in 0..w {
        for y in [0, h - 1] {
            if near_white(img, x, y) && !bg[(y * w + x) as usize] {
                bg[(y * w + x) as usize] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..h {
        for x in [0, w - 1] {
            if near_white(img, x, y) && !bg[(y * w + x) as usize] {
                bg[(y * w + x) as usize] = true;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx < w && ny < h && !bg[(ny * w + nx) as usize] && near_white(img, nx, ny) {
                bg[(ny * w + nx) as usize] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if bg[(y * w + x) as usize] {
                img.get_pixel_mut(x, y)[3] = 0;
            }
        }
    }
    // Despill solo en la franja pegada al fondo y solo en pixeles
    // claros de baja saturacion (antialias contra blanco). Se
    // desmultiplica el blanco para recuperar el color del contorno;
    // un blanco legitimo del borde (tenis) conserva casi todo su alfa.
    let orig = img.clone();
    for y in 0..h {
        for x in 0..w {
            if bg[(y * w + x) as usize] {
                continue;
            }
            let touches_bg = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ]
            .iter()
            .any(|&(nx, ny)| nx < w && ny < h && bg[(ny * w + nx) as usize]);
            if !touches_bg {
                continue;
            }
            let p = orig.get_pixel(x, y).0;
            let (mn, mx) = mn_mx(&p);
            if mn <= 200 || mx - mn >= 40 {
                continue; // contorno oscuro o color: intacto
            }
            // alfa segun distancia al blanco, piso alto para blancos
            // legitimos: mn=240 -> 0.75, mn=215 -> 1.0
            let keep = ((255.0 - mn as f32) / 60.0).clamp(0.55, 1.0);
            let px = img.get_pixel_mut(x, y);
            for c in 0..3 {
                px[c] = (((p[c] as f32 - (1.0 - keep) * 255.0) / keep).clamp(0.0, 255.0)) as u8;
            }
            px[3] = (255.0 * keep) as u8;
        }
    }
}

/// Repara detalles claros semitransparentes de hojas ya
/// transparentes danadas por el proceso viejo (alfa por distancia al
/// blanco) y por el downscale a celda chica (tematicas 1024).
///
/// v1.6.1 solo reparaba el interior (distancia > 2 px al fondo),
/// pero en Navidad el peluche/pompon/tenis/humo son bandas de
/// 1-2 px pegadas al fondo: casi todo el detalle claro semitransparente
/// quedaba fuera y a 96 se perdia. Ahora:
/// - claro (mn > 185, baja saturacion) con alfa >= 64: alfa 255,
///   este en el interior o pegado al borde. Es detalle del
///   personaje (peluche, papel, tenis, humo), no fondo: el fondo
///   ya es transparente y no se toca ningun pixel alfa <= 20.
/// - claro con alfa 32-63: se refuerza a 128, suficiente para que
///   el humo fino y la orilla del peluche no desaparezcan al
///   escalar, sin engrosar la silueta con una caja blanca.
/// - alfa < 32 queda como antialias/halo y lo limpia
///   clean_alpha_noise; no se resucita fondo blanco.
pub fn restore_interior_whites(img: &mut RgbaImage) {
    for p in img.pixels_mut() {
        if p[3] < 32 || p[3] >= 245 {
            continue;
        }
        let (mn, mx) = mn_mx(&p.0);
        if mn <= 185 || mx - mn >= 70 {
            continue;
        }
        p[3] = if p[3] >= 64 { 255 } else { p[3].max(128) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn sheet_white_bg() -> RgbaImage {
        // 40x40 fondo blanco, personaje: contorno oscuro con tenis
        // crema (235,228,210) y papel blanco encerrados.
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([255, 255, 255, 255]));
        for y in 10..30 {
            for x in 10..30 {
                img.put_pixel(x, y, Rgba([60, 60, 70, 255])); // contorno/cuerpo
            }
        }
        for y in 14..22 {
            for x in 14..26 {
                img.put_pixel(x, y, Rgba([250, 248, 240, 255])); // papel
            }
        }
        for y in 24..28 {
            for x in 14..26 {
                img.put_pixel(x, y, Rgba([235, 228, 210, 255])); // tenis crema
            }
        }
        img
    }

    #[test]
    fn fondo_fuera_blancos_dentro_intactos() {
        let mut img = sheet_white_bg();
        remove_white_background(&mut img);
        assert_eq!(img.get_pixel(0, 0)[3], 0, "fondo transparente");
        assert_eq!(img.get_pixel(20, 18)[3], 255, "papel blanco intacto");
        assert_eq!(img.get_pixel(20, 26)[3], 255, "tenis crema intacto");
        assert_eq!(img.get_pixel(20, 26).0[..3], [235, 228, 210]);
    }

    #[test]
    fn blanco_que_toca_fondo_no_se_lo_come_el_flood() {
        // Tenis crema pegado al borde inferior, sin contorno abajo:
        // el flood estricto no debe entrar (235 no es casi-blanco).
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([255, 255, 255, 255]));
        for y in 30..40 {
            for x in 15..25 {
                img.put_pixel(x, y, Rgba([238, 232, 218, 255]));
            }
        }
        remove_white_background(&mut img);
        assert!(img.get_pixel(20, 35)[3] >= 200, "tenis conserva alfa");
        assert_eq!(img.get_pixel(0, 0)[3], 0);
    }

    #[test]
    fn repara_blanco_interior_semitransparente() {
        // Hoja ya transparente danada: papel con alfa 120 interior.
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([0, 0, 0, 0]));
        for y in 8..32 {
            for x in 8..32 {
                img.put_pixel(x, y, Rgba([70, 70, 80, 255]));
            }
        }
        for y in 14..26 {
            for x in 14..26 {
                img.put_pixel(x, y, Rgba([245, 240, 230, 120]));
            }
        }
        restore_interior_whites(&mut img);
        assert_eq!(img.get_pixel(20, 20)[3], 255, "papel restaurado");
        assert_eq!(img.get_pixel(0, 0)[3], 0, "fondo sigue transparente");
    }

    #[test]
    fn borde_ligero_solo_fuera_de_la_silueta() {
        let mut img = RgbaImage::from_pixel(96, 96, Rgba([0, 0, 0, 0]));
        for y in 30..66 {
            for x in 30..66 {
                img.put_pixel(x, y, Rgba([250, 248, 240, 255])); // blanco
            }
        }
        add_soft_outline(&mut img);
        assert_eq!(
            img.get_pixel(48, 48).0,
            [250, 248, 240, 255],
            "interior intacto"
        );
        let borde = img.get_pixel(29, 48).0;
        assert!(
            borde[3] > 80 && borde[0] < 40,
            "anillo oscuro fuera: {borde:?}"
        );
        assert_eq!(img.get_pixel(0, 0)[3], 0, "lejos sigue transparente");
    }

    #[test]
    fn humo_fino_claro_se_refuerza_sin_resucitar_fondo() {
        // Humo fino claro pegado al fondo (alfa 110): en v1.6.1 se
        // perdia; ahora se refuerza. El fondo alfa 0 no se toca y
        // el halo alfa < 32 tampoco se resucita.
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([0, 0, 0, 0]));
        for y in 18..22 {
            for x in 10..30 {
                img.put_pixel(x, y, Rgba([230, 230, 230, 110]));
            }
        }
        img.put_pixel(20, 17, Rgba([240, 240, 240, 20]));
        restore_interior_whites(&mut img);
        assert_eq!(img.get_pixel(20, 18)[3], 255, "humo claro reforzado");
        assert_eq!(img.get_pixel(20, 17)[3], 20, "halo no resucitado");
        assert_eq!(img.get_pixel(0, 0)[3], 0, "fondo sigue transparente");
    }

    #[test]
    fn peluche_en_el_borde_recupera_alfa() {
        // Caso Navidad v1.6.2: banda de peluche de 2 px pegada al
        // fondo, alfa parcial. La reparacion solo-interior no la
        // tocaba; ahora recupera alfa sin crear caja.
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([0, 0, 0, 0]));
        for y in 10..30 {
            for x in 10..30 {
                img.put_pixel(x, y, Rgba([190, 40, 40, 255])); // traje
            }
        }
        for y in 28..30 {
            for x in 10..30 {
                img.put_pixel(x, y, Rgba([250, 246, 238, 90])); // peluche
            }
        }
        img.put_pixel(20, 30, Rgba([250, 246, 238, 40])); // orilla debil
        restore_interior_whites(&mut img);
        assert_eq!(img.get_pixel(20, 29)[3], 255, "peluche del borde solido");
        assert_eq!(img.get_pixel(20, 30)[3], 128, "orilla debil reforzada");
        assert_eq!(img.get_pixel(20, 31)[3], 0, "sin caja blanca nueva");
    }

    #[test]
    fn borde_no_sobrescribe_humo_semitransparente() {
        // v1.6.1: el borde negro sobrescribia pixeles alfa <= 40 y
        // convertia el humo blanco en rizos negros. Ahora solo
        // rellena transparente (alfa <= 20) fuera del nucleo.
        let mut img = RgbaImage::from_pixel(96, 96, Rgba([0, 0, 0, 0]));
        for y in 30..66 {
            for x in 30..66 {
                img.put_pixel(x, y, Rgba([190, 40, 40, 255]));
            }
        }
        img.put_pixel(28, 48, Rgba([240, 240, 240, 35])); // humo
        add_soft_outline(&mut img);
        assert_eq!(img.get_pixel(28, 48).0, [240, 240, 240, 35], "humo intacto");
        let borde = img.get_pixel(29, 48).0;
        assert!(borde[3] > 80 && borde[0] < 40, "anillo fuera: {borde:?}");
    }
}

/// Borde negro ligero alrededor de la silueta (idea de Leoneel,
/// probada en v1.6.1, afinado en v1.6.2): anillo suave solo por
/// fuera del nucleo del personaje (alfa >= 128). Solo rellena
/// pixeles transparentes (alfa <= 20): nunca sobrescribe detalle
/// semitransparente, porque en v1.6.1 convertia el humo y la
/// orilla del peluche (alfa <= 40) en rizos/manchas negras y el
/// anillo salia punteado al seguir la franja semitransparente.
/// Grosor: 1 px hasta tamano 128, 2 px arriba; alfa suave
/// (120/75) para separar blancos en fondo claro sin ensuciar.
pub fn add_soft_outline(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    let (wu, hu) = (w as usize, h as usize);
    let px = if w <= 128 { 1usize } else { 2usize };
    // distancia BFS desde el nucleo opaco (alfa >= 128)
    let mut dist = vec![u32::MAX; wu * hu];
    let mut queue = VecDeque::new();
    for (i, p) in img.pixels().enumerate() {
        if p[3] >= 128 {
            dist[i] = 0;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        if dist[i] as usize >= px {
            continue;
        }
        let (x, y) = (i % wu, i / wu);
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx < wu && ny < hu {
                let ni = ny * wu + nx;
                if dist[ni] == u32::MAX {
                    dist[ni] = dist[i] + 1;
                    queue.push_back(ni);
                }
            }
        }
    }
    for (i, p) in img.pixels_mut().enumerate() {
        let d = dist[i] as usize;
        if d == 0 || d > px || p[3] > 20 {
            continue;
        }
        let a = if d == 1 { 120 } else { 75 };
        *p = image::Rgba([18, 18, 22, a]);
    }
}
