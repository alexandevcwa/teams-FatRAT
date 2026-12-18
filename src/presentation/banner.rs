use owo_colors::OwoColorize;
use rand::Rng;

const TIPS: &[&str] = &[
    "Use 'show options' to inspect payload parameters and 'exploit' to deploy the FatRAT.",
    "Use 'set STRATEGY sync' to nudge the cursor in rhythm with the FatRAT's footsteps.",
    "Use 'set STRATEGY jiggle' for zero-drift micro-movements while you read or code.",
    "Use 'set SCALE 6' to make an extra-chonky pixel-art FatRAT on HiDPI monitors.",
    "Type 'status' at any time to check active Wayland/X11/Win32 backends and move counters.",
    "Run directly from scripts with 'teams-fatrat --run --interval 20 --strategy jiggle'.",
];

const FAT_RAT_ART_CLASSIC: &str = r#"
                     _..----.._       _
                   .'  .--.    "-.  (0)_
       '-.__.-'"'=:|   ,  _)_ \__ . c\'-..
                    '''------'---''---'-"
             .---.   _...---..._
            /     \.'           '.
           |  (O)                 \    [ CHONK LEVEL: MAXIMUM ]
            \     /   .       .    |
       _..---'---'   / \     / \   /
     .'             |   '---'   |.'
    /    _..---.._   \         /
   |   .'         '.  '-------'
    \  '-----------'
"#;

const FAT_RAT_ART_GUS: &str = r#"
               (\-.     .-/)
                \  '-.-'  /
                 '-.   .-'
                 /  o o  \       _🧀_
                ( ==  ^  == )   .'o  o'.
                 )         (   /   o    \
                /           \ '----------'
               |  .       .  |
               \  \       /  /
             ___'. '-----' .'___
            (((___)       (___)))
"#;

const FAT_RAT_ART_PIXEL: &str = r#"
                  ▄▄▄   ▄▄▄
                 █▒▒▒█ █▒▒▒█
          ▄▄▄▄▄▄▄█▒▓▒█▄█▒▓▒█
        ▄██░░░░░░░██▒▒███▒▒█
       ██░░▓▓▓▓▓▓░░░███████▄▄
      ██░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█▀███▄
   ▄▄██░▓▓▓▓▓▓█████▓▓▓▓▓▓██▄████
  █▒▒██░▓▓▓▓█████████▓▓▓▓▓▓░░░▒▒█
   ▀▀██▄▓▓▓███████████▓▓▓▓▓▀▀▀░░
       ██▒▒█████████▒▒██
       ▀▀▀▀▀         ▀▀▀▀▀
"#;

const LOGO_TEAMS_FATRAT: &str = r#"
  ______                           ______      __  ____  ___  ______
 /_  __/___  ____ _____ ___  ____/ ____/___ _/ /_/ __ \/   |/_  __/
  / / / _ \/ __ `/ __ `__ \/ ___/ /_  / __ `/ __/ /_/ / /| | / /
 / / /  __/ /_/ / / / / / (__  ) __/ / /_/ / /_/ _, _/ ___ |/ /
/_/  \___/\__,_/_/ /_/ /_/____/_/    \__,_/\__/_/ |_/_/  |_/_/
"#;

/// Renders the Kali Linux `msfconsole`-inspired banner with ASCII Fat Rat art and module counters.
pub struct BannerRenderer;

impl BannerRenderer {
    pub fn print_random(mouse_backend: &str, overlay_backend: &str) {
        let mut rng = rand::thread_rng();
        let idx = rng.gen_range(0..3);
        Self::print_by_index(idx, mouse_backend, overlay_backend);
    }

    pub fn print_by_index(index: usize, mouse_backend: &str, overlay_backend: &str) {
        let mut rng = rand::thread_rng();
        let tip = TIPS[rng.gen_range(0..TIPS.len())];

        match index % 3 {
            0 => println!("{}", FAT_RAT_ART_CLASSIC.bright_black().bold()),
            1 => println!("{}", FAT_RAT_ART_GUS.yellow().bold()),
            _ => println!("{}", FAT_RAT_ART_PIXEL.bright_cyan()),
        }

        println!("{}", LOGO_TEAMS_FATRAT.bright_red().bold());

        let version_banner = format!(
            "{:<42}",
            format!("teams-fatrat v{}", env!("CARGO_PKG_VERSION"))
        );
        println!("       =[ {}]", version_banner.bright_yellow().bold());
        println!(
            "+ -- --=[ {} - {}   ]",
            "3 movement strategies".bright_green(),
            "3 pixel-art states".bright_cyan()
        );
        println!(
            "+ -- --=[ mouse: {:<18} overlay: {:<13} ]",
            mouse_backend.bright_magenta(),
            overlay_backend.bright_magenta()
        );
        println!(
            "+ -- --=[ {}: {} ]\n",
            "Tip".bright_blue().bold(),
            tip.white()
        );
    }
}
