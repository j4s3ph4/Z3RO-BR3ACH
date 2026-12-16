use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct SocState {
    pub step: u8,
    pub score: u16,
    pub confidence: u8,
    pub evidence: u8,
    pub contained: bool,
    pub resolved: bool,
    pub log: Vec<String>,
}
impl Default for SocState {
    fn default() -> Self {
        Self { step: 0, score: 0, confidence: 0, evidence: 0, contained: false, resolved: false,
            log: vec!["ALERT // Simulated training endpoint reports unusual outbound activity.".into()] }
    }
}
impl SocState {
    pub fn act(&mut self, action: usize) {
        if self.resolved { return; }
        match action {
            0 if self.step == 0 => {
                self.confidence = 80;
                self.score += 25;
                self.log.push("VALIDATION // Correlated synthetic alert with approved lab baseline.".into());
                self.step = 1;
            }
            1 if self.step == 1 => {
                self.contained = true;
                self.score += 25;
                self.log.push("CONTAINMENT // Simulated lab endpoint isolated; no real device changed.".into());
                self.step = 2;
            }
            2 if self.step == 2 => {
                self.evidence = 100;
                self.score += 25;
                self.log.push("EVIDENCE // Preserved synthetic event timeline and hashes.".into());
                self.step = 3;
            }
            3 if self.step == 3 => {
                self.score += 25;
                self.resolved = true;
                self.log.push("CLOSED // Incident documented; recovery and lessons assigned.".into());
            }
            _ => self.log.push("ACTION UNAVAILABLE // Complete the current incident stage first.".into()),
        }
    }
    pub fn reset(&mut self) { *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incident_requires_ordered_defensive_actions() {
        let mut s = SocState::default();
        s.act(1);
        assert!(!s.contained);
        s.act(0);
        s.act(1);
        s.act(2);
        s.act(3);
        assert!(s.resolved);
        assert_eq!(s.score, 100);
        assert_eq!(s.evidence, 100);
    }
    #[test]
    fn resolved_incident_cannot_be_scored_again() {
        let mut s = SocState::default();
        for action in 0..4 { s.act(action); }
        s.act(3);
        assert_eq!(s.score, 100);
    }
}
