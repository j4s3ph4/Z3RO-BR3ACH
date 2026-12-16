use serde::{Deserialize, Serialize};

fn default_zero() -> u8 { 0 }

#[derive(Clone, Serialize, Deserialize)]
pub struct IncidentRecord {
    pub title: String,
    pub severity: String,
    pub role: String,
    pub score: u16,
    pub confidence: u8,
    pub evidence: u8,
    pub contained: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SocState {
    pub step: u8,
    pub score: u16,
    pub confidence: u8,
    pub evidence: u8,
    pub contained: bool,
    pub resolved: bool,
    pub log: Vec<String>,
    #[serde(default)]
    pub incident_index: u8,
    #[serde(default = "default_zero")]
    pub role: u8,
    #[serde(default)]
    pub history: Vec<IncidentRecord>,
    #[serde(default)]
    pub incident_score_start: u16,
}
const INCIDENTS: [(&str, &str); 3] = [
    ("UNUSUAL OUTBOUND ACTIVITY", "MEDIUM"),
    ("UNEXPECTED CONFIGURATION CHANGE", "HIGH"),
    ("SUSPICIOUS AUTHENTICATION ALERT", "HIGH"),
];
impl Default for SocState {
    fn default() -> Self {
        Self {
            step: 0, score: 0, confidence: 0, evidence: 0, contained: false, resolved: false,
            log: vec!["ALERT // Synthetic training telemetry queued for review.".into()],
            incident_index: 0, role: 0, history: Vec::new(), incident_score_start: 0,
        }
    }
}
impl SocState {
    pub fn incident_title(&self) -> &'static str { INCIDENTS[self.incident_index.min(2) as usize].0 }
    pub fn severity(&self) -> &'static str { INCIDENTS[self.incident_index.min(2) as usize].1 }
    pub fn role_name(&self) -> &'static str {
        match self.role { 1 => "RESPONSE COORDINATOR", 2 => "EVIDENCE CUSTODIAN", _ => "INCIDENT ANALYST" }
    }
    pub fn set_role(&mut self, role: u8) { if role <= 2 { self.role = role; } }
    pub fn average_incident_score(&self) -> u16 {
        if self.history.is_empty() { 0 } else {
            self.history.iter().map(|record| u32::from(record.score)).sum::<u32>()
                .checked_div(self.history.len() as u32).unwrap_or(0) as u16
        }
    }
    fn record_incident(&mut self) {
        self.history.push(IncidentRecord {
            title: self.incident_title().to_string(),
            severity: self.severity().to_string(),
            role: self.role_name().to_string(),
            score: self.score.saturating_sub(self.incident_score_start),
            confidence: self.confidence,
            evidence: self.evidence,
            contained: self.contained,
        });
        if self.history.len() > 20 { self.history.remove(0); }
        self.incident_score_start = self.score;
    }
    pub fn act(&mut self, action: usize) {
        if self.resolved { return; }
        match action {
            0 if self.step == 0 => {
                self.confidence = 80;
                self.score = self.score.saturating_add(25);
                self.log.push(format!("VALIDATION // {} correlated with approved synthetic baseline.", self.incident_title()));
                self.step = 1;
            }
            1 if self.step == 1 => {
                self.contained = true;
                self.score = self.score.saturating_add(25);
                self.log.push("CONTAINMENT // Training endpoint marked isolated; no real device changed.".into());
                self.step = 2;
            }
            2 if self.step == 2 => {
                self.evidence = self.evidence.saturating_add(33).min(100);
                self.score = self.score.saturating_add(25);
                self.log.push("EVIDENCE // Synthetic event timeline and integrity notes preserved.".into());
                self.step = 3;
            }
            3 if self.step == 3 => {
                self.score = self.score.saturating_add(25);
                self.record_incident();
                self.log.push("REVIEW // Recovery owner, impact summary and lessons recorded.".into());
                if self.incident_index + 1 >= INCIDENTS.len() as u8 {
                    self.resolved = true;
                    self.evidence = 100;
                    self.log.push("CAMPAIGN CLOSED // Three simulated incidents reviewed; after-action report ready.".into());
                } else {
                    self.incident_index += 1;
                    self.step = 0;
                    self.log.push(format!("NEXT ALERT // {} // Severity {}", self.incident_title(), self.severity()));
                }
            }
            _ => self.log.push("ACTION UNAVAILABLE // Complete the current incident stage first.".into()),
        }
    }
    pub fn reset(&mut self) {
        let history = std::mem::take(&mut self.history);
        *self = Self::default();
        self.history = history;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn complete_campaign(s: &mut SocState) {
        for _ in 0..3 { for action in 0..4 { s.act(action); } }
    }
    #[test]
    fn incident_requires_ordered_defensive_actions() {
        let mut s = SocState::default();
        s.act(1);
        assert!(!s.contained);
        for action in 0..4 { s.act(action); }
        assert_eq!(s.incident_index, 1);
        assert!(!s.resolved);
        assert_eq!(s.score, 100);
    }
    #[test]
    fn campaign_completes_three_incidents() {
        let mut s = SocState::default();
        complete_campaign(&mut s);
        assert!(s.resolved);
        assert_eq!(s.score, 300);
        assert_eq!(s.evidence, 100);
        assert_eq!(s.history.len(), 3);
        assert!(s.history.iter().all(|record| record.score == 100 && record.contained));
        assert_eq!(s.average_incident_score(), 100);
    }
    #[test]
    fn resolved_campaign_cannot_be_scored_again() {
        let mut s = SocState::default();
        complete_campaign(&mut s);
        s.act(3);
        assert_eq!(s.score, 300);
    }
    #[test]
    fn legacy_soc_profile_defaults_history_safely() {
        let old = r#"{"step":0,"score":0,"confidence":0,"evidence":0,"contained":false,"resolved":false,"log":[]}"#;
        let state: SocState = serde_json::from_str(old).expect("legacy SOC profile should load");
        assert!(state.history.is_empty());
        assert_eq!(state.average_incident_score(), 0);
    }
    #[test]
    fn restarting_campaign_preserves_incident_history() {
        let mut s = SocState::default();
        complete_campaign(&mut s);
        s.reset();
        assert!(!s.resolved);
        assert_eq!(s.score, 0);
        assert_eq!(s.history.len(), 3);
        assert_eq!(s.average_incident_score(), 100);
    }
    #[test]
    fn role_selection_is_bounded() {
        let mut s = SocState::default();
        s.set_role(2);
        assert_eq!(s.role_name(), "EVIDENCE CUSTODIAN");
        s.set_role(9);
        assert_eq!(s.role, 2);
    }
}
