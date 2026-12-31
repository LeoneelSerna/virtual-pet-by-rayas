//! Generación de prompts para crear la plantilla (sprite sheet 8×8)
//! de la mascota del usuario, y de cada temática. Lógica pura, sin
//! Windows: se prueba con `cargo test` en cualquier plataforma.
//!
//! La estructura sigue lo aprendido con la hoja de Rayas (filas en
//! orden fijo, cuadro por cuadro, regla anti-copia, contacto con el
//! suelo), pero la identidad es 100% la descripción del usuario:
//! nada de Rayas, nada de cigarro.

/// Datos que el asistente pregunta al usuario.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    pub user_name: String,
    pub pet_name: String,
    pub description: String,
}

impl Profile {
    /// ¿Ya contestó las tres preguntas del asistente?
    pub fn is_complete(&self) -> bool {
        !self.user_name.trim().is_empty()
            && !self.pet_name.trim().is_empty()
            && !self.description.trim().is_empty()
    }
}

/// Outfit/ambiente de cada una de las 16 temáticas, para el prompt.
/// La descripción del usuario manda en la identidad; esto solo se
/// suma como vestuario de la fecha.
pub fn theme_outfit(slug: &str) -> &'static str {
    match slug {
        "ano-nuevo" => "New Year's Eve party outfit: elegant dark jacket or dress with gold accents, a small gold party hat or headband, confetti sparkles in the air around it (tiny, never covering the character)",
        "reyes" => "Three Kings Day (Día de Reyes) outfit: a royal crown that stays ON in all 64 frames (including climbing and falling), a regal cape in deep red or purple with gold trim, festive and noble",
        "san-valentin" => "Valentine's Day outfit: red and pink clothing, a heart-shaped accessory (bow, pin or headband), small floating hearts around it (tiny, never covering the character)",
        "san-patricio" => "St. Patrick's Day outfit: green clothing, a green leprechaun-style hat that stays on in all frames, a shamrock/clover accessory",
        "primavera" => "Spring outfit: light pastel clothing, a flower crown or flowers as accessory, fresh and cheerful, a few tiny petals floating around",
        "dia-nino" => "Children's Day (Día del Niño) outfit: colorful playful clothing, a party hat, a small balloon or toy as accessory, extra cheerful expression",
        "star-wars" => "Space-opera outfit inspired by classic sci-fi movies: a hooded robe or pilot-style jacket, a glowing energy sword prop held safely at its side (never covering the face), stars sparkle around it",
        "dia-madres" => "Mother's Day outfit: elegant clothing with a bouquet of flowers it carries or wears as accessory, warm and loving expression",
        "dia-padre" => "Father's Day outfit: a nice shirt or jacket, a tie or bow tie, a small gift box or trophy as accessory, proud expression",
        "verano" => "Summer outfit: beach clothing (shorts, light shirt or swimsuit cover), sunglasses, a sun hat or beach ball as accessory, sunny and relaxed",
        "independencia-usa" => "Fourth of July outfit: red, white and blue clothing with stars and stripes motifs, a small flag accessory, tiny fireworks sparkles in the background air",
        "independencia-mexico" => "Mexican Independence Day outfit: green, white and red clothing, a traditional charro-style hat or a tricolor bow, festive patriotic mood",
        "halloween" => "Halloween costume: a cute-spooky costume (witch hat, vampire cape or pumpkin outfit), a small pumpkin accessory; the face must stay fully visible in every frame, never covered by the costume",
        "dia-muertos" => "Día de Muertos outfit: elegant festive clothing with marigold flowers (cempasúchil) as accessory or flower crown, subtle calavera face-paint details that keep its own face recognizable, warm candlelight mood",
        "revolucion" => "Mexican Revolution Day outfit: traditional revolutionary-era clothing, a wide-brimmed sombrero or bandolier-style sash across the chest, brave and festive expression",
        "navidad" => "Christmas outfit: red Santa-style suit or sweater with white trim, a Santa hat that stays on in all 64 frames, a small gift box or ornament as accessory, tiny snowflakes around it",
        _ => "festive themed outfit matching the celebration, keeping its face and identity fully visible",
    }
}

/// Prompt completo para la plantilla base, con la descripción del
/// usuario como identidad obligatoria.
pub fn base_prompt(profile: &Profile) -> String {
    build_prompt(profile, None)
}

/// Prompt para una temática: misma identidad, outfit de la fecha.
pub fn theme_prompt(profile: &Profile, theme_name: &str, outfit: &str) -> String {
    build_prompt(profile, Some((theme_name, outfit)))
}

fn build_prompt(profile: &Profile, theme: Option<(&str, &str)>) -> String {
    let pet = if profile.pet_name.trim().is_empty() {
        "my virtual pet"
    } else {
        profile.pet_name.trim()
    };
    let desc = profile.description.trim();
    let theme_block = match theme {
        Some((name, outfit)) => format!(
            "\nTHEMED VERSION — {name}:\nThis sheet is the {name} version of the SAME character. Keep its identity, face, colors, proportions and signature details EXACTLY as described above; only add this themed outfit/accessories: {outfit}. The themed accessories must appear in ALL 64 frames (never drop the hat/crown/accessory in any row, not even climbing, falling or sleeping — if it sleeps, the accessory rests beside it or stays on). Do not redesign the character for the theme.\n"
        ),
        None => String::new(),
    };
    format!(
        r#"Create a professional 2D game sprite sheet of ONE consistent character: {pet}, my virtual desktop pet.

CHARACTER IDENTITY — MANDATORY, NEVER CHANGES (all 64 frames):
{desc}
Every detail in that description is mandatory identity: species, colors, markings, face, clothing, accessories and personality must look the SAME in all 64 frames. Never drop, swap or redesign any described detail in any row. Only pose, expression and secondary motion change between frames. Cute chibi mascot proportions: big head, compact body, short limbs, readable at small size (96x96). It stands, walks, runs, climbs, falls, hides and writes UPRIGHT like a little mascot character, unless the description says otherwise. Draw the FAR limbs slightly DARKER than the near ones so both arms and both legs always read as separate limbs crossing past each other.
{theme_block}
OUTPUT — STRICT:
- One single PNG, exactly 2048x2048, REAL transparent background (alpha). Only the sheet: no caption, no title, no text, no numbers, no labels, no borders, no grid lines, no watermark. If transparency is impossible, flat pure white background only — never black, never checkerboard.
- Exact grid 8 columns x 8 rows, mathematically even. Each cell exactly 256x256. One action per row, 8 frames left to right, in this EXACT row order: Row 1 IDLE, Row 2 WALK, Row 3 RUN, Row 4 CLIMB, Row 5 FALL, Row 6 SLEEP, Row 7 BOX, Row 8 WRITE.
- The character fills 75-85% of each cell height, centered, at least 16px transparent padding on all sides. Nothing cropped, nothing crossing into a neighboring cell; tail, ears and props complete inside the cell.
- Clean empty gutters between cells: nothing touches a cell border. Clean alpha edges: no dark halo, no black speckles, no semi-transparent fringe — must look clean over a dark background. White/light details must stay solid and visible, never eaten by the transparency.
- WALK, RUN and CLIMB rows in side profile facing RIGHT (the program flips them for left). No floor, no shadow, no scenery, no background objects. Only props allowed in the whole sheet: cardboard box (row 7) and paper + pencil (row 8). ABSOLUTELY NO ladder, NO rope, NO wall, NO bricks, NO ledge, NO window, NO branch in the climb row — it climbs an invisible surface that is never drawn.

THE GOLDEN RULE — EVERY FRAME MUST VISIBLY DIFFER:
Generators fail by copying one pose 8 times. Forbidden in every row. Compare each frame with its neighbors before output: limb positions, body height, expression and secondary motion must all progress visibly. Overlay any two consecutive frames: limbs must NOT line up. Two consecutive frames that look like copies = that row FAILED, redraw it. Each row loops: frame 8 flows back into frame 1 without a jump (except FALL, which ends landing on its feet).

ANIMATION FEEL:
Alive, with weight: anticipation before jumps, squash on landing, stretch in the air, secondary motion lagging behind the body (ears, tail, clothing, accessories), head bobbing on each foot contact, hips and shoulders counter-rotating while walking and running. Never a flat sticker sliding around, never a frozen pose repeated.

GROUND CONTACT (IDLE, WALK, RUN, BOX, WRITE rows):
Invisible ground line at 92% of cell height, near the very bottom, at the EXACT same height in every frame of the row. Feet, box bottom and sitting base rest ON that line, never floating mid-cell, never sinking below it.

================================================================
ROW 1 — IDLE (standing, facing slightly right, calm and alive)
Frame 1 NEUTRAL: standing tall, both feet flat on the ground line, arms relaxed, calm happy expression.
Frame 2 BREATH IN: chest rises, head lifts slightly, secondary details lift.
Frame 3 HEAD TILT: head tilts to one side, weight shifts onto one leg, other heel lifting slightly.
Frame 4 SLOW BLINK: eyelids low, shoulders drop, arms hang looser.
Frame 5 BREATH OUT: body squashes slightly, sinks a touch, knees soften.
Frame 6 HEAD CENTER: head back to center, weight shifts to the other leg, one foot tapping.
Frame 7 SMALL GESTURE: one hand/paw lifts in a tiny wave or adjusts its clothing/accessory, ears/antennae perk.
Frame 8 SETTLE: back toward frame 1 pose, ready to loop.
ANTI-COPY: body height, head tilt, weight leg and expression differ in every frame.

================================================================
ROW 2 — WALK (walk cycle, side profile facing RIGHT, calm marching, NOT running, NOT floating)
Torso vertical, head on top, two arms swinging at its sides, two legs doing a real walk cycle. Legs long enough to stride: in contact frames the feet are separated by about 40% of the cell width, one clearly AHEAD of the body, one clearly BEHIND it, outside the body silhouette. GROUND CONTACT, MOST IMPORTANT: in EVERY frame at least one foot is planted FLAT on the ground line bearing its weight, planted sole at the exact same height in all 8 frames; in contact frames 1 and 5 BOTH feet touch (front heel down toe up, back toe down heel up); never both feet in the air. EXAGGERATED ARM SWING in counterphase: forward hand reaches IN FRONT OF THE BELLY, back hand BEHIND THE BACK, never both arms hanging straight down; left arm forward when right leg is forward. Hips tilt one way, shoulders the opposite. Body LOWEST on contact frames 1 and 5, HIGHEST on passing frames 3 and 7.
Frame 1 CONTACT (right step): RIGHT leg extended AHEAD, heel on the ground line, toe up; LEFT leg stretched BEHIND on its toe only, heel lifted high, pushing off. Wide open scissor. LEFT arm forward, RIGHT arm behind back. Body LOWEST.
Frame 2 DOWN / LOADING: RIGHT foot flat under the hip, knee bent absorbing weight; LEFT leg lifting off behind, knee bending, foot just clear of the ground. Arms swinging through neutral. Body low, starting to rise.
Frame 3 PASSING: RIGHT leg straight and vertical under the hip, foot flat, body HIGHEST and stretched tall; LEFT knee lifted and bent, foot passing beside the right ankle, clearly OFF the ground.
Frame 4 UP / REACH: body still high, RIGHT heel rising, rolling onto its toe behind; LEFT leg reaching AHEAD, knee straightening, heel about to strike, toe up. RIGHT arm forward, LEFT arm back.
Frame 5 CONTACT (left step, mirror of frame 1): LEFT leg AHEAD, heel striking, toe up; RIGHT leg BEHIND on its toe, heel high, pushing off. Wide scissor opposite to frame 1. RIGHT arm forward, LEFT arm back. Body LOWEST.
Frame 6 DOWN / LOADING: LEFT foot flat under the hip, knee bent; RIGHT leg lifting behind, knee bending, foot just off the ground.
Frame 7 PASSING: LEFT leg straight vertical, body HIGHEST and tall; RIGHT knee lifted, foot swinging past the left ankle, off the ground.
Frame 8 UP / REACH: LEFT heel rising onto toe behind; RIGHT leg reaching AHEAD, heel about to strike, toe up; LEFT arm forward, RIGHT arm back. Flows into frame 1 — seamless loop.
ANTI-COPY MEASURABLE: leading foot ALTERNATES (right ahead frames 1-2, left ahead frames 5-6; same foot leading all 8 = FAILED row). Foot separation WIDE in frames 1/5, CLOSE with one lifted in frames 3/7. Head HIGHER in frames 3/7 than 1/5. Arm swing REVERSES between frame 1 and frame 5. Both feet visible in all 8 frames.

================================================================
ROW 3 — RUN (run cycle, side profile facing RIGHT, fast and stretched, silhouette UNMISTAKABLY different from walk)
Torso leaning FORWARD into the run, stride much bigger (feet separated by ~60% of cell width at contact), knees driving HIGH, arms pumping hard with bent elbows (hands at chest height, not hanging), clothing/accessories streaming back. Unlike walk, there IS a flight phase: in frames 3 and 7 BOTH feet are OFF the ground. Body lowest at contact, highest in flight.
Frame 1 CONTACT (right): RIGHT leg reaching far AHEAD, striking heel-first; LEFT leg trailing far BEHIND, toe just leaving the ground. LEFT arm pumped forward, RIGHT arm back. Body low, leaning forward.
Frame 2 DRIVE: RIGHT foot flat under the hip, knee bent deep loading like a spring; LEFT knee driving UP high in front of the belly. Arms pumping through, body compressed lowest.
Frame 3 FLIGHT: BOTH feet OFF the ground — RIGHT leg extended behind pushing off, toe pointed; LEFT leg reaching ahead preparing to land. Body stretched long and HIGHEST.
Frame 4 REACH (left): LEFT leg extended far AHEAD, about to strike, toe up; RIGHT leg trailing behind, knee bent, foot kicking up. RIGHT arm forward, LEFT arm back.
Frame 5 CONTACT (left, mirror of frame 1): LEFT leg striking far ahead, RIGHT leg trailing far behind on its toe. RIGHT arm pumped forward, LEFT arm back. Body low, leaning forward.
Frame 6 DRIVE: LEFT foot flat, knee bent deep; RIGHT knee driving UP high in front of the belly. Body compressed lowest.
Frame 7 FLIGHT: BOTH feet OFF the ground — LEFT leg extended behind, toe pointed; RIGHT leg reaching ahead. Body stretched and HIGHEST.
Frame 8 REACH (right): RIGHT leg far AHEAD about to strike, LEFT foot kicking up behind. LEFT arm forward, RIGHT arm back. Flows into frame 1 — seamless loop.
ANTI-COPY MEASURABLE: flight frames 3/7 have NO foot on the ground line (if every frame touches the ground, it reads as walk = FAILED). Stride wider and lean stronger than row 2 in every frame. Leading leg alternates. Knees drive up to belly height in frames 2/6. Arms bent and pumping, never hanging.

================================================================
ROW 4 — CLIMB (climbing an INVISIBLE vertical surface, side profile / slight three-quarter facing RIGHT, looking UP)
Body pressed against an invisible wall on its RIGHT side — the wall is NEVER drawn: NO ladder, NO rope, NO wall, NO bricks, NO ledge, NO props of any kind, only the character. Torso vertical, head tilted up, gaze toward the top-right. Both arms reach UPWARD gripping the invisible wall above its head. Both legs and both feet fully visible, toes pointing right toward the wall. Secondary details (tail, ears, clothing) hang DOWN behind it swinging with a lag.
THE ALTERNATION — MOST IMPORTANT RULE: real cross-crawl, opposite arm and opposite leg together. RIGHT knee UP + LEFT arm UP, then LEFT knee UP + RIGHT arm UP. The raised knee SWAPS SIDES halfway through the row. In frames 1-2 the RIGHT foot is planted HIGH (hip height or above), clearly HIGHER than the left foot by at least 25% of the cell height, left leg extended DOWN pushing on its toe, LEFT arm stretched highest overhead. In frames 5-6 the exact MIRROR: LEFT foot high, right leg down pushing, RIGHT arm highest. The feet must visibly TRADE HEIGHTS between frame 2 and frame 5, scissoring past each other like pedaling upward. If the same knee is raised in all 8 frames, the row FAILED. If both feet stay at the same height, the row FAILED.
Frame 1 REACH (right knee up): RIGHT knee bent high, foot planted high; LEFT leg long and straight below, foot low on its toe pushing. LEFT arm fully overhead; RIGHT arm bent beside its head. Body stretched long, head up.
Frame 2 PULL-UP: body pulled UP toward the high hand, elbows bending, chin rising; RIGHT knee still high; LEFT leg starting to lift, knee beginning to bend.
Frame 3 CROSSOVER: legs PASSING mid-scissor — LEFT knee lifting up past the right leg; RIGHT leg extending down to push. Arms trading: RIGHT arm reaching up past the left.
Frame 4 REACH (left knee up, mirror of frame 1): LEFT knee bent high, foot planted high; RIGHT leg long and straight below, foot low on its toe. RIGHT arm fully overhead; LEFT arm bent beside its head. Frame 1's pose must NOT repeat here.
Frame 5 PULL-UP (mirror of frame 2): body pulled up toward the high right hand; LEFT knee high; RIGHT leg lifting off.
Frame 6 CROSSOVER (mirror of frame 3): RIGHT knee lifting past the left leg; LEFT leg extending down to push.
Frame 7 REACH (right knee up, like frame 1 but NOT a copy): RIGHT knee high, LEFT leg straight below pushing, LEFT arm highest, head turned up a touch more.
Frame 8 PULL-UP into loop: body pulling up, RIGHT knee driving, LEFT leg lifting toward the next crossover. Flows into frame 1 — climbing forever.
ANTI-COPY MEASURABLE: raised knee alternates (right high frames 1-2 and 7-8, left high frames 4-5). Foot heights trade places. Highest hand alternates opposite the raised knee. Body stretched long in reach frames 1/4/7, compressed in crossover 3/6.

================================================================
ROW 5 — FALL (airborne in ALL 8 frames, falling DOWN, ends landing ON ITS FEET)
It falls through empty air inside the cell — no floor drawn, no scenery. The row tells a story: slip, tumble, right itself, land ready. The LAST TWO frames are UPRIGHT with both feet pointing DOWN, ready to land. NEVER a head-down dive at the end, NEVER lying on its back in the final frames, NEVER sitting in the air.
Frame 1 SLIP: just lost its footing, body tilting back, arms flailing UP, legs kicking forward, surprised expression.
Frame 2 TILT BACK: leaning further back, belly facing up, both feet kicking in the air, arms windmilling.
Frame 3 TUMBLE: briefly upside down mid-flip, head lower than hips, limbs paddling.
Frame 4 RIGHTING: twisting back toward upright, torso rotating, arms paddling for balance, legs swinging down under it, determined expression.
Frame 5 ALMOST UPRIGHT: body vertical again, legs spread wide like a parachute, arms out to the sides for balance.
Frame 6 UPRIGHT: fully upright, BOTH feet pointing DOWN below it, arms slightly out, focused face.
Frame 7 LANDING PREP: upright, knees bending, feet down and slightly apart ready to absorb impact, arms reaching down-forward.
Frame 8 LANDING-READY: still in the air just above landing, upright, slight crouch, both feet flat and pointing DOWN at the same height, arms out, braced. This is the pose it lands in — on its feet, never seated, never head-down.
ANTI-COPY MEASURABLE: body angle changes every frame (tilt back, upside down, twisting, upright). Frames 6, 7 and 8 are upright feet-down; if frame 8 is head-down, on its back or sitting, the row FAILED.

================================================================
ROW 6 — SLEEP (curled up asleep)
It sleeps curled up on the ground line, breathing slowly, in whatever sleeping pose fits its species. NO "Z" letters drawn in the sheet — the program draws animated Z's itself, so baked-in Z's would duplicate.
Frame 1 CURL: curled tight, compact and round, eyes closed, peaceful.
Frame 2 BREATH IN: back and belly rise, body grows slightly taller.
Frame 3 HOLD: breath held, body at its roundest.
Frame 4 BREATH OUT: body squashes down rounder and lower, head nestling deeper.
Frame 5 NESTLE: head buried into its paws/arms, settled low, curled tighter.
Frame 6 DREAM TWITCH: one leg kicks gently in its sleep, ear/antenna flicks.
Frame 7 BREATH IN AGAIN: body rises again, nose twitches.
Frame 8 SETTLE: back toward frame 1 curl, loops seamlessly.
ANTI-COPY MEASURABLE: body height rises in frames 2/7 and squashes in frames 4/5 — if its outline is identical in all 8 frames, the row FAILED. Zero Z letters anywhere in the row.

================================================================
ROW 7 — BOX (hiding in a cardboard box, same box, same size, same position in all 8 frames)
One plain cardboard box with flaps, bottom resting on the ground line, identical in every frame — only the character moves. The box is never cropped and never changes size.
Frame 1 PEEK: head and both front paws/hands over the front edge, looking around, alert.
Frame 2 LOOK LEFT: head turns left, gripping the edge.
Frame 3 SINK: sinking down, only head above the edge, eyes wide.
Frame 4 HIDDEN: completely hidden — only ear/antenna tips peek above the edge, one flap wobbling.
Frame 5 STILL HIDDEN: still hidden, box wobbling slightly to one side, a tail tip or foot poking out the side.
Frame 6 POP UP: bursts up fast with squash-and-stretch, body stretched tall out of the box, happy open smile, arms up, box tilting a bit.
Frame 7 PROUD: paws/hands on the edge, belly squashed on the box rim, chest puffed, proud expression, one foot kicking happily.
Frame 8 CALM: settling back to frame 1 peek pose, calm, loops seamlessly.
ANTI-COPY MEASURABLE: visible height changes dramatically (full head frame 1, ear tips only frame 4, stretched tall frame 6). If it is at the same height in all 8 frames, the row FAILED. Box identical in all 8 frames.

================================================================
ROW 8 — WRITE (sitting, writing on paper with a pencil)
It sits on the ground line with a sheet of paper in front and a pencil in one hand/paw, writing happily. Paper and pencil are the only props; the paper stays in the same place in all 8 frames.
Frame 1 START: sitting, pencil touching the paper, looking down at it, other hand holding the paper edge.
Frame 2 SCRIBBLE: pencil moving right, head bobbing slightly, tongue tip of concentration optional.
Frame 3 PAUSE: pencil lifted, head tilts thinking, looking up-left.
Frame 4 IDEA: eyes light up, pencil raised like a lightbulb moment, smile.
Frame 5 WRITE FAST: pencil scribbling quickly, body leaning in, secondary details bouncing.
Frame 6 CHECK: leaning back a little, admiring the paper, proud nod.
Frame 7 WRITE AGAIN: back to writing, slower and careful, head low.
Frame 8 FINISH: pencil down, happy satisfied expression, paper slightly lifted showing scribble lines (no readable text). Loops back to frame 1.
ANTI-COPY MEASURABLE: pencil position and head angle change every frame; sitting base stays planted on the ground line.

================================================================
FINAL SELF-CHECK before output:
1. Exactly 2048x2048, transparent background, 8x8 grid of 256x256 cells, rows in order IDLE, WALK, RUN, CLIMB, FALL, SLEEP, BOX, WRITE.
2. The character matches the identity description in all 64 frames; no described detail dropped anywhere.
3. No two consecutive frames are copies; walk/run leading foot alternates; climb raised knee alternates; fall ends upright feet-down; sleep has zero Z letters; box identical in row 7.
4. Nothing cropped, nothing crossing cell borders, clean gutters, clean alpha edges, white details solid.
5. No text, labels, numbers, borders, grid lines, floor, shadow or scenery anywhere."#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Profile {
        Profile {
            user_name: "Leoneel".into(),
            pet_name: "Panchito".into(),
            description: "un ajolote rosa con sombrero de paja y mochila azul".into(),
        }
    }

    #[test]
    fn prompt_incluye_descripcion_y_reglas() {
        let p = base_prompt(&sample());
        assert!(p.contains("Panchito"));
        assert!(p.contains("ajolote rosa con sombrero de paja"));
        assert!(p.contains("2048x2048"));
        assert!(p.contains("Row 1 IDLE, Row 2 WALK, Row 3 RUN, Row 4 CLIMB, Row 5 FALL, Row 6 SLEEP, Row 7 BOX, Row 8 WRITE"));
        // Sin identidad de Rayas: ni cigarro ni gato atigrado.
        assert!(!p.to_lowercase().contains("cigarette"));
        assert!(!p.to_lowercase().contains("tabby"));
    }

    #[test]
    fn prompt_tematico_suma_outfit_sin_perder_identidad() {
        let p = theme_prompt(&sample(), "Navidad", theme_outfit("navidad"));
        assert!(p.contains("ajolote rosa"));
        assert!(p.contains("Navidad"));
        assert!(p.contains("Santa hat"));
        assert!(p.contains("ALL 64 frames"));
    }

    #[test]
    fn outfits_para_las_16() {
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
            assert!(theme_outfit(slug).len() > 40, "outfit corto: {slug}");
        }
    }

    #[test]
    fn perfil_completo() {
        assert!(sample().is_complete());
        assert!(!Profile::default().is_complete());
    }
}
