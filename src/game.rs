use serde::{Deserialize, Serialize};

/// Civilian resilience campaign state. Scenarios teach preparedness and protection,
/// not combat, weapons use, targeting, or offensive tactics.
#[derive(Clone, Serialize, Deserialize)]
pub struct GameState {
    pub x: usize,
    pub y: usize,
    pub alert: u8,
    pub supplies: u8,
    pub rescued: bool,
    pub radio_fixed: bool,
    pub completed: bool,
    pub message: String,
    #[serde(default)]
    pub stage: u8,
    #[serde(default = "default_hundred")]
    pub health: u8,
    #[serde(default = "default_hundred")]
    pub stamina: u8,
    #[serde(default = "default_hundred")]
    pub trust: u8,
    #[serde(default)]
    pub evidence: u8,
    #[serde(default)]
    pub water: u8,
    #[serde(default)]
    pub inventory: Vec<String>,
    #[serde(default)]
    pub journal: Vec<String>,
    #[serde(default)]
    pub steps: u32,
}

fn default_hundred() -> u8 { 100 }

impl Default for GameState {
    fn default() -> Self {
        Self {
            x: 1, y: 1, alert: 0, supplies: 0, rescued: false,
            radio_fixed: false, completed: false,
            message: "Welcome to Vesper. Check your objectives and explore.".into(),
            stage: 0, health: 100, stamina: 100, trust: 50, evidence: 0,
            water: 0, inventory: Vec::new(), journal: vec![
                "FIELD GUIDE: Keep a charged phone, water, essential medication, copies of key documents, and a family contact plan.".into()
            ], steps: 0,
        }
    }
}

impl GameState {
    pub const WIDTH: usize = 12;
    pub const HEIGHT: usize = 7;
    pub const STAGES: u8 = 5;

    pub fn title(&self) -> &'static str {
        match self.stage {
            0 => "01 // ASHES ON THE BORDER",
            1 => "02 // THE FLOODLINE",
            2 => "03 // BLACKOUT PROTOCOL",
            3 => "04 // THE FIREBREAK",
            _ => "05 // SIGNAL THROUGH THE NOISE",
        }
    }

    pub fn lesson(&self) -> &'static str {
        match self.stage {
            0 => "LESSON: verify evacuation information, protect identities, and help people move together.",
            1 => "LESSON: avoid moving floodwater, isolate electrical hazards, and follow local emergency guidance.",
            2 => "LESSON: prepare backup light, power, medication, water, and a family communications plan.",
            3 => "LESSON: follow official fire warnings, prepare to leave early, and never re-enter an evacuation zone.",
            _ => "LESSON: check source, date, location and corroboration before sharing urgent claims.",
        }
    }

    fn object_at(&self, x: usize, y: usize) -> char {
        match self.stage {
            0 => match (x,y) { (8,1) => 'R', (2,5) => 'S', (9,5) => 'C', (10,1) => 'E', _ => '.' },
            1 => match (x,y) { (2,1) => 'W', (8,1) => 'R', (9,5) => 'C', (10,1) => 'E', _ => '.' },
            2 => match (x,y) { (2,5) => 'S', (8,1) => 'R', (9,5) => 'C', (10,1) => 'E', _ => '.' },
            3 => match (x,y) { (2,5) => 'S', (8,1) => 'R', (3,1) => 'W', (9,5) => 'C', (10,1) => 'E', _ => '.' },
            _ => match (x,y) { (2,5) => 'S', (8,1) => 'R', (9,5) => 'C', (10,1) => 'E', _ => '.' },
        }
    }

    pub fn tile(&self, x: usize, y: usize) -> char {
        if x >= Self::WIDTH || y >= Self::HEIGHT { return '#'; }
        if x == 0 || x == 11 || y == 0 || y == 6
            || ((x == 5 || x == 6) && y != 3)
            || (x == 8 && y == 2) { return '#'; }
        let object = self.object_at(x,y);
        if object != '.' { return object; }
        '.'
    }

    pub fn move_player(&mut self, dx: isize, dy: isize) {
        if self.completed { return; }
        if self.stamina == 0 {
            self.message = "You are exhausted. Rest with Z before moving.".into();
            return;
        }
        let nx = self.x as isize + dx;
        let ny = self.y as isize + dy;
        if nx < 0 || ny < 0 { return; }
        let (nx, ny) = (nx as usize, ny as usize);
        if self.tile(nx, ny) != '#' {
            self.x = nx;
            self.y = ny;
            self.steps = self.steps.saturating_add(1);
            self.stamina = self.stamina.saturating_sub(1);
            if self.steps % 8 == 0 { self.water = self.water.saturating_sub(1); }
            self.message = "You move through the area. Watch your stamina and surroundings.".into();
            if (nx + ny + self.stage as usize) % 5 == 0 {
                self.alert = self.alert.saturating_add(2).min(100);
            }
        } else {
            self.message = "Blocked route. Do not force unsafe access; find a marked safe path.".into();
        }
    }

    pub fn rest(&mut self) {
        self.stamina = self.stamina.saturating_add(18).min(100);
        self.alert = self.alert.saturating_sub(4);
        self.message = "You pause in a safe place, check your condition, and regain stamina.".into();
    }

    fn log(&mut self, entry: &str) {
        self.journal.push(entry.to_string());
        if self.journal.len() > 30 { self.journal.remove(0); }
    }

    fn reset_for_next_stage(&mut self) {
        self.stage = self.stage.saturating_add(1);
        self.x = 1; self.y = 1; self.alert = 0; self.supplies = 0;
        self.rescued = false; self.radio_fixed = false; self.water = 0;
        self.inventory.clear(); self.stamina = 100; self.steps = 0;
        self.message = format!("New area reached. {}", self.objective());
    }

    pub fn interact(&mut self) {
        if self.completed { return; }
        match self.object_at(self.x, self.y) {
            'S' if self.supplies == 0 => {
                self.supplies = 1;
                let item = match self.stage { 2 => "TORCH + POWER BANK", 3 => "MASK + GO-BAG", 4 => "VERIFICATION KIT", _ => "CIVILIAN AID KIT" };
                self.inventory.push(item.into());
                self.message = format!("SUPPLIES COLLECTED // {item}. Check expiry dates and keep essentials accessible.");
                self.log(&self.message.clone());
            }
            'W' if self.stage == 1 && self.water == 0 => {
                self.water = 2;
                self.supplies = 1;
                self.inventory.push("SEALED DRINKING WATER".into());
                self.message = "WATER SECURED // only sealed or treated drinking water is safe.".into();
                self.log("Flood safety: never walk, swim, or drive through floodwater.");
            }
            'W' if self.stage == 3 && self.water == 0 => {
                self.water = 1;
                self.message = "WATER POINT CHECKED // hydration secured; follow the official fire perimeter.".into();
                self.log("Wildfire safety: leave early when told; smoke can be dangerous even far from flames.");
            }
            'R' if !self.radio_fixed => {
                self.radio_fixed = true;
                self.evidence = self.evidence.saturating_add(1);
                self.trust = self.trust.saturating_add(5).min(100);
                self.message = match self.stage {
                    4 => "SOURCE VERIFIED // compare origin, timestamp and independent confirmation before sharing.".into(),
                    2 => "EMERGENCY RADIO CHECKED // use official local alerts and conserve battery.".into(),
                    _ => "COMMUNICATIONS RESTORED // trusted emergency channel confirmed.".into(),
                };
                self.log(&self.message.clone());
            }
            'C' if !self.rescued && self.supplies > 0 => {
                self.rescued = true;
                self.trust = self.trust.saturating_add(10).min(100);
                self.message = match self.stage {
                    1 => "NEIGHBOUR ASSISTED // stay clear of moving water and request trained rescue support.".into(),
                    2 => "ELDER CHECKED // confirm medication, mobility needs and a contact person.".into(),
                    3 => "FAMILY INFORMED // confirm everyone is accounted for and use the designated safe area.".into(),
                    4 => "COMMUNITY VOLUNTEER BRIEFED // correction shared without exposing private identities.".into(),
                    _ => "CIVILIAN ASSISTED // consent and dignity preserved; follow the safe route.".into(),
                };
                self.log(&self.message.clone());
            }
            'C' if !self.rescued => {
                self.message = "They need the marked supplies first. Collect the kit and return. Do not attempt a rescue beyond your training.".into();
            }
            'E' if self.rescued && self.radio_fixed && (self.stage != 1 || self.water > 0) => {
                self.log("Area objective complete. Debrief: identify what you verified, who was protected, and what you would improve.");
                if self.stage + 1 >= Self::STAGES {
                    self.completed = true;
                    self.message = "CAMPAIGN COMPLETE // five civilian resilience scenarios finished. You protected people through preparation, verification and responsible help.".into();
                } else {
                    self.reset_for_next_stage();
                }
            }
            'E' => self.message = "Support point unavailable: complete the local objectives and confirm reliable communications first.".into(),
            _ => self.message = "No interaction here. Explore the map and look for marked points of interest.".into(),
        }
    }

    pub fn inventory(&self) -> String {
        if self.inventory.is_empty() { "EMPTY".into() } else { self.inventory.join(", ") }
    }

    pub fn objective(&self) -> &'static str {
        if self.completed { "Campaign complete: all five areas resolved." }
        else if !self.radio_fixed { "Objective 1: check the marked information / radio point (R)." }
        else if self.supplies == 0 { "Objective 2: collect the local support kit (S)." }
        else if !self.rescued { "Objective 3: assist the person / community contact (C)." }
        else { "Final objective: reach the verified safe support point (E)." }
    }

    pub fn stage_number(&self) -> u8 { self.stage.saturating_add(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_cannot_walk_through_walls() {
        let mut game = GameState::default();
        game.move_player(-1, 0);
        assert_eq!((game.x, game.y), (1, 1));
        assert!(game.message.contains("Blocked"));
    }

    #[test]
    fn campaign_progresses_through_five_distinct_lessons() {
        let mut game = GameState::default();
        for stage in 0..GameState::STAGES {
            game.x=8; game.y=1; game.interact();
            match stage {
                1 => { game.x=2; game.y=1; game.interact(); }
                _ => { game.x=2; game.y=5; game.interact(); }
            }
            game.x=9; game.y=5; game.interact();
            game.x=10; game.y=1; game.interact();
            if stage + 1 < GameState::STAGES { assert_eq!(game.stage, stage+1); }
        }
        assert!(game.completed);
    }

    #[test]
    fn assistance_requires_supplies() {
        let mut game=GameState::default();
        game.x=9; game.y=5; game.interact();
        assert!(!game.rescued);
    }

    #[test]
    fn old_profile_fields_get_safe_defaults() {
        let old = r#"{"x":1,"y":1,"alert":0,"supplies":0,"rescued":false,"radio_fixed":false,"completed":false,"message":"old save"}"#;
        let state: GameState = serde_json::from_str(old).expect("legacy save should load");
        assert_eq!(state.health,100);
        assert_eq!(state.stage,0);
    }
}
