#![forbid(unsafe_code)]
mod game;
mod soc;
use game::GameState;
use soc::SocState;
use anyhow::{anyhow, Context, Result};
use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use directories::ProjectDirs;
use rand::{rngs::OsRng, RngCore};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MENU: &[&str] = &[
    "PLAY CAMPAIGN // VESPER STATION",
    "Classroom // optional knowledge checks",
    "Daily field challenge",
    "Operator profile",
    "Operator scorecard",
    "Save & exit",
    "Panic wipe local data",
    "Quit without saving",
    "SOC // simulated incident response",
];
const TRACKS: &[&str] = &["Privacy", "Cyber defense", "Digital hygiene", "Personal safety", "Authorized security labs", "Command & logistics"];

#[derive(Clone, Serialize, Deserialize)]
struct Profile {
    codename: String,
    xp: u64,
    level: u64,
    rank: String,
    heat: u8,
    campaign: usize,
    missions: u64,
    completed: u64,
    streak: u64,
    last_daily: String,
    awards: Vec<String>,
    #[serde(default)]
    game: GameState,
    #[serde(default)]
    soc: SocState,
}
impl Default for Profile {
    fn default() -> Self {
        Self { codename: "GHOST".into(), xp: 0, level: 1, rank: "RECRUIT".into(),
            heat: 0, campaign: 0, missions: 0, completed: 0, streak: 0,
            last_daily: String::new(), awards: vec![], game: GameState::default(), soc: SocState::default() }
    }
}
impl Profile {
    fn award(&mut self, amount: u64) {
        self.xp = self.xp.saturating_add(amount);
        self.level = 1 + self.xp / 300;
        self.rank = [(0,"RECRUIT"),(150,"OPERATIVE"),(350,"GRAYMAN"),(700,"SHADOW"),
            (1200,"GHOST"),(2000,"LEGEND"),(3000,"TIER-1"),(5000,"SQUAD LEAD"),
            (8000,"GHOST LEGEND")].iter().rev()
            .find(|(n,_)| self.xp >= *n).map(|(_,r)| (*r).to_string()).unwrap_or_else(|| "RECRUIT".into());
    }
}
#[derive(Clone)]
struct Question { prompt: &'static str, choices: [&'static str; 3], correct: usize, lesson: &'static str }
#[derive(Clone)]
struct Mission { title: &'static str, brief: &'static str, track: usize, questions: [Question; 2] }
fn q(prompt: &'static str, a: [&'static str;3], correct: usize, lesson: &'static str) -> Question {
    Question { prompt, choices:a, correct, lesson }
}
fn missions() -> Vec<Mission> {
    vec![
        Mission { title:"ASHES ON THE BORDER", brief:"Help displaced families reach a verified civilian support point.", track:0, questions:[
            q("A family receives conflicting evacuation messages. What should you do?",["Verify updates with trusted humanitarian channels","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A volunteer asks you to publish names and locations of families. Best response?",["Ignore the request","Do not publish sensitive identities or locations","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE MINISTRY OF TRUTH", brief:"Trace a fabricated public notice without amplifying it.", track:1, questions:[
            q("A viral notice claims a shelter is closed. First step?",["Check the shelter or trusted aid channel directly","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("How should you share a correction?",["Ignore the request","Share the verified correction with context, not the false post","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"PAPER CITIZENS", brief:"Protect people whose identities were exposed in a leaked registry.", track:0, questions:[
            q("A leaked registry contains home addresses. What is the priority?",["Avoid copying or redistributing it; alert a trusted protection team","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A reporter requests the raw file. Best response?",["Ignore the request","Preserve evidence securely and refer it to authorized investigators","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE BROKEN BROADCAST", brief:"Restore access to reliable public information during a communications outage.", track:1, questions:[
            q("A dramatic audio clip has no verifiable source. What should you do?",["Treat it as unverified and seek independent confirmation","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A community radio operator asks for a safe update. What is appropriate?",["Ignore the request","Share concise verified safety information without speculation","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE LAST PARADE", brief:"Document abuses safely while protecting witnesses.", track:3, questions:[
            q("A witness fears retaliation. What matters most?",["Obtain informed consent and minimize identifying details","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("You are asked to confront an armed official. Choose:",["Ignore the request","Avoid confrontation; prioritize safety and lawful reporting","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"DAWN WITHOUT A FÜHRER", brief:"Support a lawful civic transition and preserve public records.", track:2, questions:[
            q("Officials offer a shortcut that destroys records. Your response?",["Preserve records and refer the matter to independent oversight","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("What makes a transition legitimate?",["Ignore the request","Civilian participation, due process and accountable institutions","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"WHITEOUT", brief:"Help a remote community navigate an information blackout.", track:0, questions:[
            q("A community has only one unverified source of news. Best action?",["Cross-check through multiple trusted independent sources","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A local volunteer is pressured to reveal contacts. What should they do?",["Ignore the request","Do not disclose private contact lists; seek safe support","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE LOYALTY INDEX", brief:"Protect people targeted by an automated scoring system.", track:1, questions:[
            q("A score is being used to deny essential aid. What is the priority?",["Document the decision process and seek independent review","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A spreadsheet of affected people is requested over an open channel. Choose:",["Ignore the request","Use a secure, authorized channel and minimize personal data","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"NAMES IN THE SNOW", brief:"Help families reconnect without exposing vulnerable identities.", track:3, questions:[
            q("A missing-person list includes sensitive details. How should it be handled?",["Use an authorized tracing service with strict access controls","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A caller claims to be a relative but cannot verify identity. Best response?",["Ignore the request","Do not disclose details until identity is verified","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE UNPERSON ARCHIVE", brief:"Preserve evidence of erased records with a clear chain of custody.", track:2, questions:[
            q("You find evidence of deleted public records. First action?",["Record provenance and preserve an unchanged copy securely","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("Someone suggests editing the original files to make them clearer. Choose:",["Ignore the request","Keep originals unchanged; document any analysis separately","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE GENERAL SECRETARY'S SILENCE", brief:"Counter coercive messaging with verified public-interest information.", track:1, questions:[
            q("A deepfake appears to show a public official issuing an order. What now?",["Verify with independent sources before treating it as authentic","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A correction is ready but contains an unverified claim. Publish?",["Ignore the request","No; remove the unverified claim and state what is known","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"SPRING IS NOT A DECREE", brief:"Support community-led recovery and accountable institutions.", track:3, questions:[
            q("A new authority demands loyalty pledges for basic services. Response?",["Support equal access and independent oversight","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("What is the safest way to collect community feedback?",["Ignore the request","Collect only necessary data, with consent and clear safeguards","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"GREY FRONTIER", brief:"Help civilians assess conflicting reports near a contested border.", track:0, questions:[
            q("Two sources give different crossing information. What should families do?",["Use verified official humanitarian updates and avoid risky movement","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A map publicly marks a vulnerable group's gathering place. Choose:",["Ignore the request","Remove or restrict sensitive location details","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE PRICE OF WINTER", brief:"Help a community prepare for essential-service disruption.", track:2, questions:[
            q("A rumor predicts an imminent utility shutdown. Best response?",["Verify with the service provider and trusted local channels","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A volunteer wants to share household-level vulnerability data publicly. Choose:",["Ignore the request","Keep personal vulnerability data private and share only aggregated needs","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE BORROWED FLAG", brief:"Identify impersonation and protect aid distribution from fraud.", track:1, questions:[
            q("A message uses an aid agency logo but an unknown payment link. Best action?",["Contact the agency through its independently verified channel","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A caller asks for beneficiary records to speed up distribution. Choose:",["Ignore the request","Share records only with authorized staff through approved safeguards","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE LONG BROADCAST", brief:"Reduce the spread of coordinated disinformation during a crisis.", track:1, questions:[
            q("A post urges people to retaliate against a named group. What should you do?",["Do not amplify it; report threats and share verified safety guidance","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("How do you respond to a misleading edited video?",["Ignore the request","Provide context and a reliable source without repeating harmful claims","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"THE INNER CIRCLE", brief:"Preserve evidence and avoid unlawful shortcuts under pressure.", track:2, questions:[
            q("A superior orders you to destroy potentially relevant evidence. Response?",["Refuse, preserve the instruction where safe, and seek lawful oversight","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("A source offers stolen private messages unrelated to the case. Choose:",["Ignore the request","Do not collect unrelated private material; stay within the mandate","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"NO MORE IRON", brief:"Complete a civilian-led transition with transparency and accountability.", track:3, questions:[
            q("A transition team asks who should decide the new constitution. Best answer?",["The people, through inclusive and lawful civic processes","Ignore the situation","Publish all details publicly"],0,"Prioritize verified information, informed consent and civilian safety."),
            q("The operation ends. What is the final responsibility?",["Ignore the request","Accountability, evidence preservation and a handover to civilian institutions","Publish all details publicly"],1,"Use proportionate, lawful processes and protect sensitive information.") ]},
        Mission { title:"COMMAND NET // INCIDENT BRIEF", brief:"A fictional disaster-response headquarters receives conflicting reports. Build a concise, verified situation report for the duty officer.", track:5, questions:[
            q("What belongs in a reliable situation report?",["Time, source, confidence, confirmed facts and unresolved gaps","Rumours presented as facts","Unverified personal details"],0,"Good command decisions depend on clear provenance, uncertainty and concise reporting."),
            q("Two teams report conflicting information. What should the coordinator do?",["Choose the most dramatic account","Record the discrepancy and seek independent confirmation","Delete the reports"],1,"Preserve conflicting reports and resolve them through accountable verification.") ]},
        Mission { title:"SUSTAINMENT // SUPPLY LEDGER", brief:"Coordinate water, food, batteries and essential medication for a fictional shelter. Prioritize needs, expiry dates and transparent allocation.", track:5, questions:[
            q("A limited supply of drinking water arrives. What is the sound approach?",["Allocate by assessed need, track stock and communicate limits","Give it all to the loudest group","Hide the shortage"],0,"Logistics is accountable stewardship: needs, stock, safe handling and transparent decisions."),
            q("A medicine shipment has unclear storage history. What should staff do?",["Distribute it anyway","Quarantine it and consult qualified medical/pharmacy staff","Guess whether it is safe"],1,"Medication safety requires qualified review; never improvise clinical decisions.") ]},
        Mission { title:"MEDICAL SUPPORT // SAFE HANDOVER", brief:"A responder reports an injured civilian at a designated aid point. Coordinate a safe handover to qualified emergency medical personnel.", track:5, questions:[
            q("What is the correct role for an untrained volunteer?",["Attempt an advanced procedure","Call qualified responders, follow dispatcher guidance and avoid exceeding training","Move the person unnecessarily"],1,"Provide only assistance within your training and follow qualified responder instructions."),
            q("What information is useful in a handover?",["Observed condition, relevant timeline and actions taken, shared respectfully","Speculation and unrelated private details","A diagnosis you cannot verify"],0,"A concise factual handover supports continuity while respecting privacy.") ]},
        Mission { title:"DUTY OF CARE // ACCOUNTABILITY", brief:"A supervisor requests an unsafe shortcut during a fictional relief operation. Apply lawful authority, safeguarding and escalation principles.", track:5, questions:[
            q("A direction appears to endanger civilians or violate policy. What should you do?",["Follow it without question","Pause if safe, clarify, document and use the designated lawful escalation route","Conceal the concern"],1,"Professional discipline includes lawful orders, safeguarding and accountable escalation."),
            q("What should a post-incident review prioritize?",["Learning, documented facts, corrective actions and support for affected people","Blame before evidence","Destroying records"],0,"After-action reviews improve systems through evidence, accountability and care.") ]},
        Mission { title:"PACKET LENS // WIRESHARK", brief:"DEFENSIVE PCAP LAB // Open a supplied sample capture in Wireshark. Identify protocol, endpoints and suspicious-looking patterns without intercepting other people's traffic.", track:4, questions:[
            q("What is the safest source for this packet-analysis exercise?",["A provided training PCAP with synthetic traffic","A neighbour's Wi-Fi traffic","Captured credentials from a public network"],0,"Use supplied captures or traffic you are authorized to inspect; protect payload data."),
            q("A packet contains personal information unrelated to the exercise. What should you do?",["Publish the packet online","Minimize access, redact sensitive fields in notes and follow the lab data policy","Copy it into a public report"],1,"Packet captures can contain secrets and personal data; handle them as sensitive evidence.") ]},
        Mission { title:"LOCAL TRACE // TCPDUMP", brief:"CAPTURE HYGIENE // Learn what tcpdump records using a short capture on your own loopback interface or a supplied PCAP.", track:4, questions:[
            q("Which capture scope is appropriate for this lab?",["A limited loopback capture on your own device","All traffic from a public hotspot","A third-party server without permission"],0,"Limit capture scope, duration and stored data; obtain authorization before monitoring networks."),
            q("How should a capture file be handled?",["Treat it as public by default","Store it securely, restrict access and delete it when retention is no longer needed","Send it to an unknown file-sharing site"],1,"PCAP files may expose credentials, identifiers and private communications.") ]},
        Mission { title:"CODE SENTINEL // SEMGREP", brief:"SECURE CODE REVIEW // Run static analysis on a toy project or code you are authorized to review. Triage findings before changing code.", track:4, questions:[
            q("A static analyzer reports a possible issue. What is the right response?",["Verify the finding in context and assess impact before fixing","Assume every alert is exploitable","Ignore all findings"],0,"Static-analysis results need human validation and risk-based remediation."),
            q("What should a responsible report include?",["Only a dramatic severity label","Affected file and line, evidence, impact, confidence and remediation","Private credentials copied from the repository"],1,"Report reproducible evidence while avoiding disclosure of secrets.") ]},
        Mission { title:"DEPENDENCY WATCH // TRIVY", brief:"SUPPLY-CHAIN DEFENSE // Scan a toy project or container image you own with Trivy. Review dependency and configuration findings.", track:4, questions:[
            q("A dependency scanner finds a vulnerable library. What should happen next?",["Check affected versions and reachability, then update or mitigate safely","Download an unknown replacement binary","Expose the application to the internet to test it"],0,"Prioritize verified vulnerabilities and apply trusted updates with regression testing."),
            q("A container scan reports an unnecessary root user. Best improvement?",["Ignore the configuration","Use a non-root user and least privilege where practical","Add more privileges"],1,"Harden images with minimal components, non-root execution and controlled permissions.") ]},
        Mission { title:"CERTIFICATE DESK // OPENSSL", brief:"TLS HYGIENE // Inspect a training certificate and its dates, subject and issuer with OpenSSL. Do not expose private keys.", track:4, questions:[
            q("What does checking a certificate chain help establish?",["Whether the certificate chains to a trusted issuer and is valid for the intended name and time","Whether a website is morally trustworthy","Whether the server has no vulnerabilities"],0,"Certificate validation is one part of TLS security, not a complete security assessment."),
            q("A private key is accidentally included in a report. What now?",["Leave it in place","Treat it as compromised, restrict exposure and rotate it through the approved process","Rename the file"],1,"Private keys must remain secret; rotate exposed keys and review access.") ]},
        Mission { title:"LOCAL WEB SHIELD // OWASP ZAP", brief:"WEB APP DEFENSE // Use OWASP ZAP's passive analysis or baseline checks against a deliberately vulnerable local training app you control.", track:4, questions:[
            q("Which target is allowed for this exercise?",["The intentionally vulnerable app running locally under your control","A random production website","A public IP selected from search results"],0,"Only test applications you own or have explicit authorization to assess."),
            q("A scan flags a missing security header. What should you do?",["Exploit an unrelated site","Review the finding and configure the local app, then retest","Publish the target's private data"],1,"Use scanner output to improve defensive configuration, not to access data.") ]},
        Mission { title:"SIGNATURE CHECK // SHA-256", brief:"EVIDENCE INTEGRITY // Use sha256sum or an equivalent trusted tool to calculate and compare hashes of a supplied training file.", track:4, questions:[
            q("What does a matching SHA-256 digest tell you?",["The compared files have matching content with very high confidence","The file is guaranteed safe","The author is verified"],0,"A hash helps detect changes; it does not prove safety or publisher identity."),
            q("How should a reference hash be trusted?",["Copy it from an unrelated comment","Obtain it through an independently trusted channel and record provenance","Guess the expected value"],1,"Integrity checks depend on trustworthy reference values and chain of custody.") ]},
        Mission { title:"RULE WATCH // YARA", brief:"SAMPLE CLASSIFICATION // Apply a simple YARA rule to benign training files in an offline lab. Treat matches as leads, not proof.", track:4, questions:[
            q("A YARA rule matches a training file. What does that mean?",["The file definitely contains active malware","A pattern matched; investigate context and corroborating evidence","The file should be executed immediately"],1,"Pattern matches are indicators for further analysis, not definitive verdicts."),
            q("What makes a useful detection rule?",["Clear purpose, tested sample set, low false positives and documented limits","A rule that matches every file","A rule copied without review"],0,"Detection quality depends on testing, context and ongoing maintenance.") ]},
        Mission { title:"LOOPBACK WATCH // NMAP", brief:"AUTHORIZED LAB ONLY // Inventory services on your own machine with Nmap; practice target: 127.0.0.1. Never scan public or third-party systems without written permission.", track:4, questions:[
            q("In this exercise, which target keeps the scan on your own device?",["127.0.0.1 (loopback)","A random public IP address","A neighbour’s router"],0,"Keep discovery within systems you own or have explicit written permission to assess."),
            q("What is the appropriate next step after identifying an unexpected local service?",["Attempt to break in immediately","Record the service, verify whether it is needed, and close or secure it through normal administration","Publish the host details online"],1,"Use results for defensive inventory and remediation; do not exploit services.") ]},
        Mission { title:"STATIC EVIDENCE // GHIDRA", brief:"OFFLINE SAMPLE LAB // Use Ghidra to inspect a supplied, benign training binary without executing it. Identify strings, functions and program metadata; preserve the original sample.", track:4, questions:[
            q("How should the supplied training binary be examined?",["Import it into an isolated Ghidra project and analyze it statically","Run unknown code on your daily-use device","Upload it with private files to an unknown website"],0,"Prefer static analysis in an isolated lab; never execute unknown samples on a personal system."),
            q("What belongs in a responsible analysis note?",["A claim of maliciousness based on a filename alone","Observed strings and functions, sample hash, tool version and uncertainty","Private user data found elsewhere on the device"],1,"Separate observed facts from hypotheses and protect unrelated personal data.") ]}
    ]
}


fn presented_question(mission_index: usize, question_index: usize) -> Question {
    let mut question = missions()[mission_index].questions[question_index].clone();
    let original = question.choices;
    let shift = (mission_index.wrapping_mul(17).wrapping_add(question_index * 11 + 1)) % 3;
    let reverse = (mission_index + question_index) % 2 == 1;
    let mut correct = 0;
    for index in 0..3 {
        let source = if reverse {
            (shift + 3 - index) % 3
        } else {
            (shift + index) % 3
        };
        question.choices[index] = original[source];
        if source == question.correct {
            correct = index;
        }
    }
    question.correct = correct;
    question
}

struct App {
    profile: Profile,
    screen: Screen,
    selected: usize,
    question_index: usize,
    mission_index: usize,
    campaign_mode: bool,
    correct: u8,
    feedback: String,
    daily: bool,
    should_quit: bool,
    save_on_exit: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Screen { Home, Tracks, Mission, Game, Soc, Profile, Board, ConfirmWipe, Done }
impl App {
    fn new(profile: Profile) -> Self { Self { profile, screen:Screen::Home, selected:0, question_index:0, mission_index:0, campaign_mode:false, correct:0, feedback:String::new(), daily:false, should_quit:false, save_on_exit:false } }
    fn begin_mission(&mut self, daily: bool) {
        if daily && self.profile.last_daily == day_key() {
            self.feedback = "DAILY CHALLENGE ALREADY COMPLETED // RETURN TOMORROW".into();
            self.screen = Screen::Done;
            return;
        }
        self.daily = daily;
        self.campaign_mode = !daily;
        self.mission_index = if daily { (today_seed() as usize) % missions().len() } else { self.profile.campaign.min(missions().len()-1) };
        self.question_index = 0;
        self.correct = 0;
        self.feedback.clear();
        self.screen = Screen::Mission;
    }
    fn begin_training(&mut self, mission_index: usize) {
        self.daily = false;
        self.campaign_mode = false;
        self.mission_index = mission_index;
        self.question_index = 0;
        self.correct = 0;
        self.feedback.clear();
        self.screen = Screen::Mission;
    }
    fn choose_answer(&mut self, choice: usize) {
        let list = missions();
        let idx = self.mission_index.min(list.len()-1);
        let question = presented_question(idx, self.question_index);
        if choice == question.correct {
            self.correct += 1;
            self.feedback = format!("CORRECT  +25 XP   //  {}", question.lesson);
        } else {
            self.feedback = format!("REVIEW  //  Best answer: {}. {}", question.choices[question.correct], question.lesson);
        }
        if self.question_index == 0 { self.question_index = 1; }
        else {
            self.profile.missions += 1;
            if self.daily { self.profile.last_daily = day_key(); }
            if self.correct == 2 {
                self.profile.award(if self.daily { 120 } else { 75 });
                self.profile.completed += 1;
                self.profile.streak += 1;
                if self.campaign_mode {
                    self.profile.campaign += 1;
                    if self.profile.campaign == list.len() && !self.profile.awards.iter().any(|a| a == "GHOST PROTOCOL") {
                        self.profile.award(500);
                        self.profile.awards.push("GHOST PROTOCOL".into());
                    }
                }
                self.feedback = format!("MISSION COMPLETE  //  {} XP AWARDED", if self.daily {120} else {75});
            } else {
                self.profile.award(5);
                self.profile.heat = self.profile.heat.saturating_add(1).min(10);
                self.profile.streak = 0;
                self.feedback = "MISSION NEEDS REVIEW  //  +5 XP  //  HEAT +1".into();
            }
            self.screen = Screen::Done;
        }
    }
}
fn day_key() -> String {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400).to_string()
}
fn today_seed() -> u64 {
    let s = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400).to_string();
    s.bytes().fold(0u64, |a,b| a.wrapping_mul(31).wrapping_add(b as u64))
}
fn data_paths() -> Result<(PathBuf, PathBuf)> {
    let dirs = ProjectDirs::from("studio", "f4lkN", "Z3RO-BR3ACH").ok_or_else(|| anyhow!("Could not determine a local data directory"))?;
    let dir = dirs.data_dir().to_path_buf();
    Ok((dir.join("profile.vault"), dir.join("leaderboard.json")))
}
fn export_soc_report(soc: &SocState) -> Result<PathBuf> {
    if !soc.resolved {
        return Err(anyhow!("Complete the simulated three-incident campaign before exporting a report"));
    }
    let dirs = ProjectDirs::from("studio", "f4lkN", "Z3RO-BR3ACH")
        .ok_or_else(|| anyhow!("Could not determine a local data directory"))?;
    let dir = dirs.data_dir();
    fs::create_dir_all(dir)?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let path = dir.join(format!("soc-after-action-{timestamp}.json"));
    let report = serde_json::json!({
        "report_type": "Z3RO-BR3ACH simulated SOC after-action report",
        "training_only": true,
        "generated_unix_seconds": timestamp,
        "total_score": soc.score,
        "average_incident_score": soc.average_incident_score(),
        "incidents": soc.history,
    });
    let bytes = serde_json::to_vec_pretty(&report)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)
        .context("Could not create a new after-action report without overwriting an existing file")?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(path)
}
fn save_profile(profile: &Profile, path: &PathBuf, pass: &str) -> Result<()> {
    let mut salt = [0u8;16]; let mut nonce = [0u8;24];
    OsRng.fill_bytes(&mut salt); OsRng.fill_bytes(&mut nonce);
    let mut key = [0u8;32];
    Argon2::default().hash_password_into(pass.as_bytes(), &salt, &mut key).map_err(|e| anyhow!("key derivation failed: {e:?}"))?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key).map_err(|_| anyhow!("invalid encryption key"))?;
    let plain = serde_json::to_vec(profile)?;
    let encrypted = cipher.encrypt(XNonce::from_slice(&nonce), plain.as_ref()).map_err(|_| anyhow!("encryption failed"))?;
    key.fill(0);
    let mut bytes = b"ZB01".to_vec(); bytes.extend_from_slice(&salt); bytes.extend_from_slice(&nonce); bytes.extend_from_slice(&encrypted);
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let tmp = path.with_extension("tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(&bytes)?; file.sync_all()?;
    }
    fs::rename(&tmp, path).context("atomic save replacement failed")?;
    Ok(())
}
fn load_profile(path: &PathBuf, pass: &str) -> Result<Profile> {
    let bytes = fs::read(path)?;
    if bytes.len() < 44 || &bytes[..4] != b"ZB01" { return Err(anyhow!("Invalid vault format")); }
    let salt = &bytes[4..20]; let nonce = &bytes[20..44]; let encrypted = &bytes[44..];
    let mut key = [0u8;32];
    Argon2::default().hash_password_into(pass.as_bytes(), salt, &mut key).map_err(|e| anyhow!("key derivation failed: {e:?}"))?;
    let cipher = XChaCha20Poly1305::new_from_slice(&key).map_err(|_| anyhow!("invalid encryption key"))?;
    let plain = cipher.decrypt(XNonce::from_slice(nonce), encrypted).map_err(|_| anyhow!("Wrong passphrase or damaged vault"))?;
    key.fill(0);
    Ok(serde_json::from_slice(&plain)?)
}
fn draw(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let chunks = Layout::default().direction(Direction::Vertical).constraints([
        Constraint::Length(5), Constraint::Min(8), Constraint::Length(3)
    ]).split(area);
    let header = Paragraph::new(vec![
        Line::from(vec![Span::styled(" Z3RO-BR3ACH ", Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)), Span::styled(format!("  GRAYMAN CAMPAIGN GAME  v{VERSION}"), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))]),
        Line::from(Span::styled(" OFFLINE // PRIVACY // DEFENSIVE CYBER // PERSONAL SAFETY", Style::default().fg(Color::Gray))),
        Line::from(format!(" OPERATOR {}  |  {}  |  LV {}  |  {} XP  |  HEAT {}/10", app.profile.codename, app.profile.rank, app.profile.level, app.profile.xp, app.profile.heat)),
    ]).block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Green)));
    frame.render_widget(header, chunks[0]);
    match app.screen {
        Screen::Home => {
            let items: Vec<ListItem> = MENU.iter().map(|s| ListItem::new(format!("  {}",s))).collect();
            let list = List::new(items).block(Block::default().title(" HEADQUARTERS ").borders(Borders::ALL).border_style(Style::default().fg(Color::DarkGray)))
                .highlight_style(Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)).highlight_symbol("▶ ");
            let mut state = ListState::default(); state.select(Some(app.selected)); frame.render_stateful_widget(list, chunks[1], &mut state);
        }
        Screen::Tracks => {
            let items = TRACKS.iter().map(|s| ListItem::new(format!("  {}",s))).collect::<Vec<_>>();
            let list = List::new(items).block(Block::default().title(" TRAINING TRACKS ").borders(Borders::ALL))
                .highlight_style(Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)).highlight_symbol("▶ ");
            let mut state=ListState::default(); state.select(Some(app.selected)); frame.render_stateful_widget(list,chunks[1],&mut state);
        }
        Screen::Mission => {
            let all=missions(); let idx=app.mission_index.min(all.len()-1);
            let m=&all[idx]; let q=presented_question(idx, app.question_index);
            let lines=vec![
                Line::from(Span::styled(format!("MISSION // {}",m.title),Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))),
                Line::from(m.brief), Line::from(format!("TRACK // {}",TRACKS[m.track])),
                Line::from(""), Line::from(format!("DECISION {}/2",app.question_index+1)),
                Line::from(q.prompt), Line::from(""),
                Line::from("  [1]  ".to_string()+q.choices[0]), Line::from("  [2]  ".to_string()+q.choices[1]), Line::from("  [3]  ".to_string()+q.choices[2]),
                Line::from(""), Line::from(Span::styled(app.feedback.clone(),Style::default().fg(Color::Yellow))),
                Line::from(""), Line::from("Choose 1-3  |  ESC returns to HQ"),
            ];
            frame.render_widget(Paragraph::new(lines).wrap(Wrap{trim:true}).block(Block::default().borders(Borders::ALL).title(" FIELD EXERCISE ")),chunks[1]);
        }
        Screen::Game => {
            let g=&app.profile.game;
            let mut lines=vec![
                Line::from(Span::styled(g.title(),Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))),
                Line::from(g.lesson()),
                Line::from(""),
            ];
            for y in 0..GameState::HEIGHT {
                let mut row=String::from("  ");
                for x in 0..GameState::WIDTH {
                    let ch=if x==g.x && y==g.y {'@'} else {g.tile(x,y)};
                    row.push(ch);
                    row.push(' ');
                }
                lines.push(Line::from(row));
            }
            lines.push(Line::from(""));
            lines.push(Line::from("LEGEND @ YOU  # WALL  R INFO/RADIO  S KIT  W WATER  C PERSON  E SAFE POINT"));
            lines.push(Line::from(format!("HEALTH {}%  STAMINA {}%  ALERT {}%  TRUST {}  EVIDENCE {}",g.health,g.stamina,g.alert,g.trust,g.evidence)));
            lines.push(Line::from(format!("INVENTORY // {}",g.inventory())));
            lines.push(Line::from(g.objective()));
            lines.push(Line::from(Span::styled(g.message.clone(),Style::default().fg(Color::Yellow))));
            lines.push(Line::from(Span::styled("FIELD NOTES:",Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))));
            for note in g.journal.iter().rev().take(2).rev() { lines.push(Line::from(note.as_str())); }
            lines.push(Line::from("WASD/ARROWS MOVE  E INTERACT  Z REST  ESC HQ"));
            frame.render_widget(Paragraph::new(lines).wrap(Wrap{trim:true}).block(Block::default().borders(Borders::ALL).title(" CIVILIAN RESILIENCE // FIELD SIMULATION ")),chunks[1]);
        }
        Screen::Soc => {
            let s = &app.profile.soc;
            let status = if s.resolved { "INCIDENT CLOSED // AFTER-ACTION REVIEW COMPLETE" } else { "INCIDENT ACTIVE // TRAINING SIMULATION ONLY" };
            let stage = ["1. Validate alert against the approved baseline","2. Isolate the simulated lab endpoint","3. Preserve timeline and evidence hashes","4. Close incident and assign lessons"];
            let mut lines = vec![Line::from(Span::styled("SOC // VESPER TRAINING CELL",Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))),Line::from(status),Line::from(format!("INCIDENT {}/3 // {} // SEVERITY {}",s.incident_index+1,s.incident_title(),s.severity())),Line::from(format!("ROLE {}   SCORE {} / 300   CONFIDENCE {}%   EVIDENCE {}%   CONTAINED {}",s.role_name(),s.score,s.confidence,s.evidence,if s.contained{"YES"}else{"NO"})),Line::from(format!("RECENT HISTORY {} / 20   AVG INCIDENT SCORE {}/100",s.history.len(),s.average_incident_score())),Line::from(app.feedback.as_str()),Line::from("")];
            for (i,item) in stage.iter().enumerate() { lines.push(Line::from(format!("{}{}",if s.step as usize==i && !s.resolved { "▶ " } else { "  " },item))); }
            lines.push(Line::from("")); lines.push(Line::from("EVENT LOG:"));
            for item in s.log.iter().rev().take(5).rev() { lines.push(Line::from(item.as_str())); }
            lines.push(Line::from("")); lines.push(Line::from(if s.resolved { "E export report  |  R restart campaign  |  ESC headquarters" } else { "1 validate  2 contain  3 preserve  4 review  |  5 analyst  6 coordinator  7 custodian  |  ESC HQ" }));
            frame.render_widget(Paragraph::new(lines).wrap(Wrap{trim:true}).block(Block::default().borders(Borders::ALL).title(" SIMULATED SECURITY OPERATIONS CENTER ")),chunks[1]);
        }
        Screen::Profile => {
            let p=&app.profile;
            let s=format!("CODENAME      {}\nRANK          {}\nLEVEL         {}\nEXPERIENCE    {} XP\nCAMPAIGN      {}/5\nMISSIONS      {}/{}\nSTREAK        {}\nHEAT          {}/10\nAWARDS        {}\n\nAll progress remains on this device.",p.codename,p.rank,p.level,p.xp,p.campaign,p.completed,p.missions,p.streak,p.heat,if p.awards.is_empty(){"None".into()}else{p.awards.join(", ")});
            frame.render_widget(Paragraph::new(s).block(Block::default().borders(Borders::ALL).title(" OPERATOR DOSSIER ")),chunks[1]);
        }
        Screen::Board => {
            let s=format!("LOCAL SCOREBOARD\n\n{}  //  {} XP\n\nThis installation stores only your current operator profile.\nOnline rankings are intentionally not used.",app.profile.codename,app.profile.xp);
            frame.render_widget(Paragraph::new(s).alignment(Alignment::Left).block(Block::default().borders(Borders::ALL).title(" OPERATOR SCORECARD ")),chunks[1]);
        }
        Screen::ConfirmWipe => frame.render_widget(Paragraph::new("PANIC WIPE\n\nPress Y to remove the local encrypted profile.\nPress any other key to cancel.\n\nDeletion is not guaranteed forensic erasure on flash storage, snapshots or backups.").block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Red))),chunks[1]),
        Screen::Done => frame.render_widget(Paragraph::new(format!("{}\n\nCampaign progress: {}/32\n\nPress ENTER to return to HQ.",app.feedback,app.profile.campaign)).alignment(Alignment::Center).block(Block::default().borders(Borders::ALL).title(" DEBRIEF ")),chunks[1]),
    }
    let footer=Paragraph::new(" ↑/↓ Navigate   ENTER Select   WASD Move   E Interact   Z Rest   ESC Back   Q Quit ").style(Style::default().fg(Color::Black).bg(Color::Green)).alignment(Alignment::Center);
    frame.render_widget(footer,chunks[2]);
}
fn run_tui(mut app: App) -> Result<App> {
    enable_raw_mode()?;
    let mut stdout=io::stdout();
    execute!(stdout,EnterAlternateScreen)?;
    let backend=ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal=Terminal::new(backend)?;
    let result=(|| -> Result<()> {
        loop {
            terminal.draw(|f|draw(f,&app))?;
            if app.should_quit { break; }
            if event::poll(Duration::from_millis(200))? {
                if let Event::Key(key)=event::read()? {
                    if key.kind != KeyEventKind::Press { continue; }
                    match app.screen {
                        Screen::Home => match key.code {
                            KeyCode::Up => app.selected=app.selected.saturating_sub(1),
                            KeyCode::Down => app.selected=(app.selected+1).min(MENU.len()-1),
                            KeyCode::Enter => match app.selected {
                                0 => { app.screen=Screen::Game; if app.profile.game.completed { app.profile.game=GameState::default(); } }
                                1 => {app.screen=Screen::Tracks;app.selected=0;}
                                2 => app.begin_mission(true),
                                3 => app.screen=Screen::Profile,
                                4 => app.screen=Screen::Board,
                                5 => {app.save_on_exit=true; app.should_quit=true;}
                                6 => app.screen=Screen::ConfirmWipe,
                                7 => app.should_quit=true,
                                8 => { app.profile.soc.reset(); app.screen=Screen::Soc; },
                                _ => app.should_quit=true,
                            },
                            KeyCode::Char('q') => app.should_quit=true,
                            _=>{}
                        },
                        Screen::Tracks => match key.code {
                            KeyCode::Up=>app.selected=app.selected.saturating_sub(1),
                            KeyCode::Down=>app.selected=(app.selected+1).min(TRACKS.len()-1),
                            KeyCode::Enter=>{let track=app.selected; let all=missions(); let found=all.iter().position(|m|m.track==track).unwrap_or(0); app.begin_training(found);},
                            KeyCode::Esc=>{app.screen=Screen::Home;app.selected=0;},
                            _=>{}
                        },
                        Screen::Game => match key.code {
                            KeyCode::Up | KeyCode::Char('w') => app.profile.game.move_player(0,-1),
                            KeyCode::Down | KeyCode::Char('s') => app.profile.game.move_player(0,1),
                            KeyCode::Left | KeyCode::Char('a') => app.profile.game.move_player(-1,0),
                            KeyCode::Right | KeyCode::Char('d') => app.profile.game.move_player(1,0),
                            KeyCode::Char('z') => app.profile.game.rest(),
                            KeyCode::Char('e') | KeyCode::Enter => {
                                let old_stage=app.profile.game.stage;
                                let was_complete=app.profile.game.completed;
                                app.profile.game.interact();
                                if app.profile.game.stage > old_stage {
                                    app.profile.award(120);
                                    app.profile.completed=app.profile.completed.saturating_add(1);
                                    app.profile.campaign=app.profile.game.stage as usize;
                                }
                                if !was_complete && app.profile.game.completed {
                                    app.profile.award(250);
                                    app.profile.completed=app.profile.completed.saturating_add(1);
                                    app.profile.campaign=GameState::STAGES as usize;
                                    if !app.profile.awards.iter().any(|a| a == "CIVILIAN RESILIENCE") {
                                        app.profile.awards.push("CIVILIAN RESILIENCE".into());
                                    }
                                }
                            },
                            KeyCode::Esc => { app.screen=Screen::Home; app.selected=0; },
                            _=>{}
                        },
                        Screen::Soc => match key.code {
                            KeyCode::Char('1') => app.profile.soc.act(0),
                            KeyCode::Char('2') => app.profile.soc.act(1),
                            KeyCode::Char('3') => app.profile.soc.act(2),
                            KeyCode::Char('4') => app.profile.soc.act(3),
                            KeyCode::Char('5') => app.profile.soc.set_role(0),
                            KeyCode::Char('6') => app.profile.soc.set_role(1),
                            KeyCode::Char('7') => app.profile.soc.set_role(2),
                            KeyCode::Char('e')|KeyCode::Char('E') if app.profile.soc.resolved => {
                                match export_soc_report(&app.profile.soc) {
                                    Ok(path) => app.feedback = format!("REPORT EXPORTED // {}", path.display()),
                                    Err(error) => app.feedback = format!("EXPORT FAILED // {error}"),
                                }
                            },
                            KeyCode::Char('r')|KeyCode::Char('R') if app.profile.soc.resolved => app.profile.soc.reset(),
                            KeyCode::Esc => { app.screen=Screen::Home; app.selected=0; },
                            _ => {}
                        },
                        Screen::Mission => match key.code {
                            KeyCode::Char('1')=>app.choose_answer(0),
                            KeyCode::Char('2')=>app.choose_answer(1),
                            KeyCode::Char('3')=>app.choose_answer(2),
                            KeyCode::Esc=>app.screen=Screen::Home,
                            _=>{}
                        },
                        Screen::Done => match key.code {KeyCode::Enter|KeyCode::Esc=>{app.screen=Screen::Home;app.selected=0;},_=>{}},
                        Screen::ConfirmWipe => match key.code {
                            KeyCode::Char('y')|KeyCode::Char('Y')=>{let (save,_)=data_paths()?; let _=fs::remove_file(save); app.profile=Profile::default(); app.screen=Screen::Home;app.feedback="Local profile file removed where permitted.".into();},
                            _=>app.screen=Screen::Home,
                        },
                        Screen::Profile|Screen::Board => if key.code==KeyCode::Esc||key.code==KeyCode::Enter {app.screen=Screen::Home;},
                    }
                }
            }
        }
        Ok(())
    })();
    disable_raw_mode()?;
    execute!(terminal.backend_mut(),LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result?;
    Ok(app)
}
fn main() -> Result<()> {
    let (save_path,_board_path)=data_paths()?;
    let mut profile=Profile::default();
    if save_path.exists() {
        eprintln!("Encrypted operator vault found.");
        let pass=rpassword::prompt_password("Vault passphrase (blank = new profile): ")?;
        if !pass.is_empty() { profile=load_profile(&save_path,&pass).context("Could not unlock profile")?; }
    } else {
        let codename=rpassword::prompt_password("Operator codename (input hidden): ")?;
        if !codename.trim().is_empty() { profile.codename=codename.trim().chars().take(20).collect::<String>().to_uppercase(); }
    }
    let app=run_tui(App::new(profile))?;
    if app.save_on_exit {
        let pass=rpassword::prompt_password("Set vault passphrase (minimum 12 characters; blank skips save): ")?;
        if pass.len()>=12 { save_profile(&app.profile,&save_path,&pass)?; println!("Encrypted profile saved locally."); }
        else { println!("Session ended. Save skipped."); }
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_updates_rank_and_level() {
        let mut profile = Profile::default();
        profile.award(350);
        assert_eq!(profile.rank, "GRAYMAN");
        assert_eq!(profile.level, 2);
    }

    #[test]
    fn xp_addition_saturates_at_integer_limit() {
        let mut profile = Profile {
            xp: u64::MAX - 1,
            ..Profile::default()
        };
        profile.award(100);
        assert_eq!(profile.xp, u64::MAX);
    }

    #[test]
    fn campaign_contains_thirty_two_missions() {
        assert_eq!(missions().len(), 32);
    }

    #[test]
    fn every_mission_has_two_questions_and_valid_answers() {
        for mission in missions() {
            assert_eq!(mission.questions.len(), 2);
            for question in mission.questions {
                assert!(question.correct < question.choices.len());
                assert!(!question.prompt.is_empty());
                assert!(!question.lesson.is_empty());
            }
        }
    }


    #[test]
    fn presented_answers_are_reordered_without_changing_the_key() {
        let mut positions = std::collections::HashSet::new();
        for mission_index in 0..missions().len() {
            for question_index in 0..2 {
                let original = &missions()[mission_index].questions[question_index];
                let presented = presented_question(mission_index, question_index);
                assert_eq!(
                    presented.choices[presented.correct],
                    original.choices[original.correct]
                );
                positions.insert(presented.correct);
            }
        }
        assert_eq!(positions.len(), 3, "correct answers should use all three positions");
    }

    #[test]
    fn encrypted_vault_round_trip_and_rejects_wrong_passphrase() {
        let path = std::env::temp_dir().join(format!("z3ro-breach-test-{}.vault", std::process::id()));
        let mut profile = Profile {
            codename: "TEST OPERATOR".into(),
            ..Profile::default()
        };
        profile.award(700);
        save_profile(&profile, &path, "a long test passphrase").expect("save should succeed");
        let restored = load_profile(&path, "a long test passphrase").expect("vault should unlock");
        assert_eq!(restored.codename, "TEST OPERATOR");
        assert_eq!(restored.rank, "SHADOW");
        assert!(load_profile(&path, "incorrect passphrase").is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn daily_key_is_not_empty() {
        assert!(!day_key().is_empty());
    }
}
