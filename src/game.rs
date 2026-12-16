use serde::{Deserialize, Serialize};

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
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            x: 1, y: 1, alert: 0, supplies: 0, rescued: false,
            radio_fixed: false, completed: false,
            message: "Find the aid cache, restore the radio, and escort the evacuee.".into(),
        }
    }
}

impl GameState {
    pub const WIDTH: usize = 12;
    pub const HEIGHT: usize = 7;

    pub fn tile(&self, x: usize, y: usize) -> char {
        if x >= Self::WIDTH || y >= Self::HEIGHT { return '#'; }
        if (x == 0 || x == 11 || y == 0 || y == 6)
            || ((x == 5 || x == 6) && y != 3)
            || (x == 8 && y == 2)
        { return '#'; }
        if x == 2 && y == 5 { return 'S'; }
        if x == 8 && y == 1 { return 'R'; }
        if x == 9 && y == 5 { return 'C'; }
        if x == 10 && y == 1 { return 'E'; }
        '.'
    }

    pub fn move_player(&mut self, dx: isize, dy: isize) {
        if self.completed { return; }
        let nx = self.x as isize + dx;
        let ny = self.y as isize + dy;
        if nx < 0 || ny < 0 { return; }
        let (nx, ny) = (nx as usize, ny as usize);
        if self.tile(nx, ny) != '#' {
            self.x = nx;
            self.y = ny;
            self.message = "You move carefully through the station.".into();
            if (nx + ny) % 4 == 0 {
                self.alert = self.alert.saturating_add(1).min(100);
            }
        } else {
            self.message = "Blocked. Find another route.".into();
        }
    }

    pub fn interact(&mut self) {
        if self.completed { return; }
        match (self.x, self.y) {
            (2, 5) if self.supplies == 0 => {
                self.supplies = 1;
                self.message = "AID CACHE SECURED // medical supplies added to inventory.".into();
            }
            (8, 1) if !self.radio_fixed => {
                self.radio_fixed = true;
                self.message = "RADIO RESTORED // verified evacuation channel is online.".into();
                self.alert = self.alert.saturating_sub(5);
            }
            (9, 5) if !self.rescued && self.supplies > 0 => {
                self.rescued = true;
                self.message = "EVACUEE SAFE // supplies delivered; follow them to the exit.".into();
            }
            (9, 5) if !self.rescued => {
                self.message = "The evacuee needs medical supplies. Find the marked aid cache first.".into();
            }
            (10, 1) if self.rescued && self.radio_fixed => {
                self.completed = true;
                self.message = "MISSION COMPLETE // civilian escorted to the verified support point.".into();
            }
            (10, 1) => self.message = "Exit locked until the radio is restored and the evacuee is safe.".into(),
            _ => self.message = "Nothing to interact with here. Explore the station.".into(),
        }
    }

    pub fn inventory(&self) -> &'static str {
        if self.supplies > 0 { "MEDICAL KIT" } else { "EMPTY" }
    }

    pub fn objective(&self) -> &'static str {
        if self.completed { "Complete: evacuee reached the support point." }
        else if !self.radio_fixed { "Objective 1/3: restore the emergency radio (R)." }
        else if self.supplies == 0 { "Objective 2/3: collect medical supplies (S)." }
        else if !self.rescued { "Objective 3/3: help the evacuee (C)." }
        else { "Final objective: escort the evacuee to the exit (E)." }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_cannot_walk_through_walls() {
        let mut game = GameState::default();
        game.move_player(-1, 0);
        assert_eq!((game.x, game.y), (1, 1));
        assert_eq!(game.message, "Blocked. Find another route.");
    }

    #[test]
    fn complete_rescue_requires_supplies_radio_and_safe_exit() {
        let mut game = GameState::default();
        game.x = 8; game.y = 1;
        game.interact();
        assert!(game.radio_fixed);
        game.x = 2; game.y = 5;
        game.interact();
        assert_eq!(game.inventory(), "MEDICAL KIT");
        game.x = 9; game.y = 5;
        game.interact();
        assert!(game.rescued);
        game.x = 10; game.y = 1;
        game.interact();
        assert!(game.completed);
    }

    #[test]
    fn evacuee_cannot_be_helped_without_supplies() {
        let mut game = GameState::default();
        game.x = 9; game.y = 5;
        game.interact();
        assert!(!game.rescued);
    }
}
