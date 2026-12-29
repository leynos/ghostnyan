//! Brief the current operation and give a debrief based on its real outcome.

use super::{
    ASH,
    Bounds,
    Departure,
    Field,
    GOLD,
    GREEN,
    Game,
    PAPER,
    Press,
    RED,
    Result,
    RgbaImage,
    STAGES,
    Status,
    bar,
    imageops,
    paper,
};

const ORDERS: [(&str, &str); 11] = [
    ("1 / 2 / 3 / 4", "Select an operative"),
    ("CLICK", "Preview a move or attack"),
    ("RIGHT CLICK", "Snapshot / aimed shot"),
    ("ENTER", "Confirm or skip playback"),
    ("T / CLICK SELF", "Turn, climb or open / close"),
    ("U", "Preview stairs or ladder"),
    ("A", "Cycle aim or component"),
    ("P / WHEEL", "Cycle weapon, up reverses"),
    ("G", "Reserve 20 AP for a shot"),
    ("SPACE", "End the squad turn"),
    ("ESC", "Pause or resume"),
];
const FIELD: [(&str, &str); 11] = [
    ("MIDDLE DRAG", "Move the view"),
    ("Q W E D", "Pan left, up, right, down"),
    ("PG UP / DN", "Floor buttons or Forward / Back"),
    ("HOME", "Centre on the operative"),
    ("Z", "Change zoom"),
    ("S / H", "Smoke 20 or heal 25"),
    ("V / L", "Vent 25 or reload 12"),
    ("F", "Toggle reduced motion"),
    ("M", "Mute all sound"),
    ("R", "Restart prompt"),
    ("EXIT", "Stop here with the item"),
];

/// Recover a person by name, e.g. Finch in the foundry.
pub(super) fn collection(item: &str) -> String {
    match item {
        "Finch" => String::from("Recover Finch."),
        _ => format!("Recover the {item}."),
    }
}

impl Press {
    /// Draw a menu over the active deployment. Live frames come from the tactical renderer.
    pub(super) fn field(&self, game: &Game, panel: &Field) -> Result<RgbaImage> {
        Ok(match panel {
            Field::Briefing(shot) => self.brief(game, shot)?,
            Field::Controls(_) => self.controls(),
            Field::Paused => self.paused(game),
            Field::Confirm(departure) => self.confirm(*departure),
            Field::Report => self.report(game),
            Field::Live | Field::Finishing | Field::Options | Field::Guide(..) => {
                return Err("expected a field menu".into());
            }
        })
    }

    /// Keep the opener's two rescues distinct from the courier missions.
    fn brief(&self, game: &Game, shot: &RgbaImage) -> Result<RgbaImage> {
        let map = &game.battle.map;
        let mut im = paper();
        imageops::replace(&mut im, shot, 220, 52);
        for y in 52..862_i32 {
            let edge = 711 + (532 - y).div_euclid(5);
            bar(&mut im, (220, y), (edge - 220, 1), [11, 16, 25, 247]);
            bar(&mut im, (edge, y), (5, 1), GOLD);
        }
        self.tag(
            &mut im,
            (83, 72),
            &format!("OP. {:02}   /   {}", map.id, map.area.to_uppercase()),
        );
        self.heading(&mut im, (Bounds(60, 129, 654, 129), PAPER), map.name);
        self.fonts
            .text(&mut im, ((80, 272), 28, GOLD), "10 ROUNDS   /   3 FLOORS");
        let dispatch = super::briefs::mission(map.id)?;
        for (line, y) in dispatch.lines.into_iter().zip([321, 354]) {
            self.fonts.text(&mut im, ((80, y), 25, PAPER), line);
        }
        let goal = collection(map.item);
        let first = if map.id == 1 {
            ("SAVE   F1", "Stop at each tenant.")
        } else if map.cast.defender(6).is_some() {
            ("POWER  F1", "Stop the linked patrol.")
        } else {
            ("POWER  F1", "Optional loader shutdown.")
        };
        let levels = [
            first,
            ("TAKE   F3", goal.as_str()),
            ("EXIT   F1", "Stop here with the item."),
        ];
        for ((label, order), y) in levels.into_iter().zip([417, 465, 513]) {
            self.fonts.text(&mut im, ((80, y), 26, GREEN), label);
            self.fonts.text(&mut im, ((252, y), 26, PAPER), order);
        }
        self.fonts.text(
            &mut im,
            ((80, 570), 22, ASH),
            "Click UP or DOWN to inspect a floor.",
        );
        self.fonts.text(
            &mut im,
            ((80, 601), 22, ASH),
            "Click the operative to climb or use a door.",
        );
        Ok(im)
    }

    /// Print the free camera and combat commands together.
    fn controls(&self) -> RgbaImage {
        let mut im = paper();
        self.section(&mut im, "CONTROLS", "FIELD MANUAL");
        for (x, list) in [(73, ORDERS), (747, FIELD)] {
            for ((label, description), y) in list.into_iter().zip((259..800).step_by(49)) {
                self.fonts.text(&mut im, ((x, y), 24, GOLD), label);
                self.fonts
                    .text(&mut im, ((x + 210, y), 24, PAPER), description);
            }
        }
        self.fonts.text(
            &mut im,
            ((446, 829), 26, GREEN),
            "Click twice or press Enter to confirm. Preview is free.",
        );
        im
    }

    fn paused(&self, game: &Game) -> RgbaImage {
        let map = &game.battle.map;
        let mut im = self.portrait(1);
        self.section(
            &mut im,
            "PAUSED",
            &format!("OP. {:02}   /   TURN {:02}", map.id, game.battle.turn),
        );
        self.heading(&mut im, (Bounds(74, 244, 741, 93), GOLD), map.name);
        im
    }

    fn confirm(&self, departure: Departure) -> RgbaImage {
        let mut im = self.portrait(1);
        let title = match departure {
            Departure::Restart => "RESTART?",
            Departure::Title => "LEAVE MISSION?",
        };
        self.section(&mut im, title, "CONFIRM ORDER");
        self.fonts.text(
            &mut im,
            ((89, 318), 30, PAPER),
            "This will abandon the current battle.",
        );
        self.fonts.text(
            &mut im,
            ((89, 372), 30, PAPER),
            "Completed missions stay unlocked.",
        );
        im
    }

    fn report(&self, game: &Game) -> RgbaImage {
        let battle = &game.battle;
        let won = battle.status == Status::Won;
        let mut im = self.portrait(u32::from(won));
        let (heading, summary) = match (won, battle.map.id) {
            (true, STAGES) => ("CAMPAIGN CLEAR", "All 29 missions are open for replay."),
            (true, 1) => ("EXTRACTED", "Registry secured. Both residents safe."),
            (true, _) => ("EXTRACTED", "Delivery confirmed. Route clear."),
            _ if battle.turn > 10 => ("TIME EXPIRED", "The squad missed the extraction window."),
            _ => ("MISSION LOST", "No operatives left in the field."),
        };
        self.section(
            &mut im,
            heading,
            &format!("AFTER ACTION   /   OP. {:02}", battle.map.id),
        );
        self.heading(
            &mut im,
            (Bounds(73, 249, 790, 96), if won { GOLD } else { RED }),
            battle.map.name,
        );
        self.fonts.text(&mut im, ((84, 378), 30, PAPER), summary);
        let living = battle.living().filter(|(i, _)| *i < 4).count();
        let outcome = format!(
            "TURN {:02} / 10     ACTIVE {living} / 4",
            battle.turn.min(10)
        );
        self.fonts.text(&mut im, ((84, 451), 28, GREEN), &outcome);
        im
    }
}
