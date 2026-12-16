#![forbid(unsafe_code)]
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
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
    time::Duration,
};

const APP: &str = "Z3RO-BR3ACH";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const MENU: &[&str] = &[
    "Resume campaign",
    "Training modules",
    "Daily challenge",
    "Operator profile",
    "Operator scorecard",
    "Save & exit",
    "Panic wipe local data",
    "Quit without saving",
];
const TRACKS: &[&str] = &["Privacy", "Cyber defense", "Digital hygiene", "Personal safety"];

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
}
impl Default for Profile {
    fn default() -> Self {
        Self { codename: "GHOST".into(), xp: 0, level: 1, rank: "RECRUIT".into(),
            heat: 0, campaign: 0, missions: 0, completed: 0, streak: 0,
            last_daily: String::new(), awards: vec![] }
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
        Mission { title:"SIGNAL CHECK", brief:"Review the information your public posts reveal.", track:0, questions:[
            q("A photo shows a street sign, gym logo and timestamp. What leaked?",["Only image quality","Location and routine clues","Nothing"],1,"Check backgrounds, metadata and recurring routines before sharing."),
            q("A stranger asks for your one-time login code. Best response?",["Share it if they sound official","Never share it; verify through a known channel","Post it publicly"],1,"Authentication codes are secrets. Never disclose them.") ]},
        Mission { title:"CREDENTIAL RESET", brief:"Respond to an unexpected account security alert.", track:1, questions:[
            q("A login alert appears that you did not initiate. First action?",["Ignore it","Use the official app/site to secure the account","Reply with your password"],1,"Use a trusted route, change credentials and revoke unknown sessions."),
            q("Which password habit is strongest?",["Reuse one complex password","Unique long passwords in a manager","Use your birthday"],1,"Unique credentials reduce the impact of password reuse.") ]},
        Mission { title:"CLEAN DEVICE", brief:"Reduce unnecessary permissions and device exposure.", track:2, questions:[
            q("An app requests unrelated contacts, mic and location access. Choose:",["Grant everything","Deny unnecessary permissions","Disable the screen lock"],1,"Apply least privilege and review permissions periodically."),
            q("A device update fixes security issues. Best habit?",["Install trusted updates promptly","Ignore updates forever","Use random update files"],0,"Install updates from official system and app channels.") ]},
        Mission { title:"SAFE ROUTE", brief:"Choose a calm, safety-first response to a concerning situation.", track:3, questions:[
            q("You feel unsafe while travelling. Priority?",["Confront the person","Move to a staffed public place and contact trusted help","Enter an isolated area"],1,"Prioritize distance, visibility and trusted assistance; avoid escalation."),
            q("Your plans change and nobody knows where you are. Best practice?",["Keep it secret","Tell a trusted contact your revised plan","Post sensitive details publicly"],1,"Share check-in details privately with someone you trust.") ]},
        Mission { title:"TRUST BOUNDARY", brief:"Recognize manipulation and protect account secrets.", track:1, questions:[
            q("An urgent caller demands a recovery phrase. You should:",["Read it out","End contact and verify independently","Send a screenshot"],1,"Never share recovery phrases; verify requests through official channels."),
            q("An unexpected attachment asks to enable macros. Choose:",["Enable macros","Do not enable; report or delete it","Rename the file"],1,"Unexpected active content is a common malware delivery route.") ]},
        Mission { title:"FIELD REVIEW", brief:"Make safer choices about public information.", track:0, questions:[
            q("A post reveals your home, commute and daily schedule. Best fix?",["Leave it public","Remove identifying detail and limit audience","Add more detail"],1,"Reduce public exposure of location and predictable routines."),
            q("A photo contains document details in the background. Before posting:",["Crop or retake it","Hope nobody notices","Add a location tag"],0,"Inspect the entire frame for accidental disclosures.") ]},
        Mission { title:"DEVICE RECOVERY", brief:"Limit exposure after losing a device.", track:2, questions:[
            q("Your phone is missing. What reduces account exposure?",["Wait a week","Use official lost-device controls and revoke sessions","Post the unlock PIN"],1,"Lock the device, contact your provider if needed and review account sessions."),
            q("What protects data if a device is lost?",["No screen lock","Strong screen lock and device encryption","A note with passwords"],1,"Use a strong screen lock and built-in device encryption.") ]},
        Mission { title:"CHECK-IN", brief:"Use trusted communication and sensible safety planning.", track:3, questions:[
            q("A planned check-in is missed. Sensible response?",["Assume the worst and confront someone","Contact the person through agreed channels and follow the safety plan","Publish their details"],1,"Use agreed check-in procedures and appropriate trusted support."),
            q("You find a suspicious unattended package. You should:",["Touch and inspect it","Keep distance and alert staff or authorities","Move it"],1,"Do not touch suspicious items; move away and notify responsible people.") ]},
        Mission { title:"LINK INSPECTION", brief:"Handle unexpected messages and suspicious links.", track:1, questions:[
            q("A delivery text links to an unfamiliar payment page. Best action?",["Enter card details","Check delivery status through the official site/app","Forward it widely"],1,"Navigate independently to the known official service."),
            q("A QR code promises a prize but has no clear source. Choose:",["Scan immediately","Verify the source and destination first","Share it"],1,"Treat unsolicited QR codes like unknown links.") ]},
        Mission { title:"GHOST PROTOCOL", brief:"Complete a final review of privacy, devices and personal safety.", track:0, questions:[
            q("Before leaving a shared computer, what should you do?",["Leave accounts open","Sign out and ensure no credentials were saved","Share your session"],1,"Sign out, close private sessions and avoid saving secrets on shared devices."),
            q("Which approach best describes good operational security?",["One dramatic trick","Small, consistent habits that reduce unnecessary exposure","Trust every request"],1,"Good OPSEC is risk-aware routine, not secrecy theatre.") ]}
    ]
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
enum Screen { Home, Tracks, Mission, Profile, Board, ConfirmWipe, Done }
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
        let question = &list[idx].questions[self.question_index];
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
        Line::from(vec![Span::styled(" Z3RO-BR3ACH ", Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)), Span::styled(format!("  GRAYMAN TRAINING SIMULATOR  v{VERSION}"), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))]),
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
            let m=&all[idx]; let q=&m.questions[app.question_index];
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
        Screen::Profile => {
            let p=&app.profile;
            let s=format!("CODENAME      {}\nRANK          {}\nLEVEL         {}\nEXPERIENCE    {} XP\nCAMPAIGN      {}/10\nMISSIONS      {}/{}\nSTREAK        {}\nHEAT          {}/10\nAWARDS        {}\n\nAll progress remains on this device.",p.codename,p.rank,p.level,p.xp,p.campaign,p.completed,p.missions,p.streak,p.heat,if p.awards.is_empty(){"None".into()}else{p.awards.join(", ")});
            frame.render_widget(Paragraph::new(s).block(Block::default().borders(Borders::ALL).title(" OPERATOR DOSSIER ")),chunks[1]);
        }
        Screen::Board => {
            let s=format!("LOCAL SCOREBOARD\n\n{}  //  {} XP\n\nThis installation stores only your current operator profile.\nOnline rankings are intentionally not used.",app.profile.codename,app.profile.xp);
            frame.render_widget(Paragraph::new(s).alignment(Alignment::Left).block(Block::default().borders(Borders::ALL).title(" OPERATOR SCORECARD ")),chunks[1]);
        }
        Screen::ConfirmWipe => frame.render_widget(Paragraph::new("PANIC WIPE\n\nPress Y to remove the local encrypted profile.\nPress any other key to cancel.\n\nDeletion is not guaranteed forensic erasure on flash storage, snapshots or backups.").block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Red))),chunks[1]),
        Screen::Done => frame.render_widget(Paragraph::new(format!("{}\n\nCampaign progress: {}/10\n\nPress ENTER to return to HQ.",app.feedback,app.profile.campaign)).alignment(Alignment::Center).block(Block::default().borders(Borders::ALL).title(" DEBRIEF ")),chunks[1]),
    }
    let footer=Paragraph::new(" ↑/↓ Navigate   ENTER Select   1-3 Answer   ESC Back   Q Quit ").style(Style::default().fg(Color::Black).bg(Color::Green)).alignment(Alignment::Center);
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
                                0 => { if app.profile.campaign>=10 {app.profile.campaign=0;} app.begin_mission(false); }
                                1 => {app.screen=Screen::Tracks;app.selected=0;}
                                2 => app.begin_mission(true),
                                3 => app.screen=Screen::Profile,
                                4 => app.screen=Screen::Board,
                                5 => {app.save_on_exit=true; app.should_quit=true;}
                                6 => app.screen=Screen::ConfirmWipe,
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
        let mut profile = Profile::default();
        profile.xp = u64::MAX - 1;
        profile.award(100);
        assert_eq!(profile.xp, u64::MAX);
    }

    #[test]
    fn campaign_contains_ten_missions() {
        assert_eq!(missions().len(), 10);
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
    fn encrypted_vault_round_trip_and_rejects_wrong_passphrase() {
        let path = std::env::temp_dir().join(format!("z3ro-breach-test-{}.vault", std::process::id()));
        let mut profile = Profile::default();
        profile.codename = "TEST OPERATOR".into();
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
