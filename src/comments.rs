use crate::win32::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SpeechPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Interactive = 3,
    Urgent = 4,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum CommentLang {
    Hindi = 0,
    English = 1,
}

pub const COMMENT_LANG_NAMES: [&str; 2] = ["Hindi (Hinglish)", "English"];

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum AppKind {
    VsCode = 0,
    CodeEditor = 1,
    FileExplorer = 2,
    Terminal = 3,
    YouTube = 4,
    GitHub = 5,
    StackOverflow = 6,
    AiChat = 7,
    SocialMedia = 8,
    Browser = 9,
    TaskManager = 10,
    Notepad = 11,
    Chat = 12,
    Media = 13,
    Calculator = 14,
    Paint = 15,
    Office = 16,
    Settings = 17,
    Gaming = 18,
}

impl AppKind {
    pub const COUNT: usize = 19;

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CommentEvent {
    Startup,
    Grab,
    GrabHigh,
    Fall,
    WindowLost,
    LandGround,
    LandWindow,
    ClickCoin,
    BlockCoin,
    StarPower,
    PipeEnter,
    PipeExit,
    Dance,
    FireToss,
    Sleep,
    WakeUp,
    SitChill,
    FollowCursor,
    CostumeChange(u8),
    SizeChange(u8),
    ResetCoins,
    AppOpened(AppKind),
}

const STARTUP_LINES: &[&str] = &[
    "Namaste boss! Kaam shuru karein?",
    "Haan bhai, aa gaya main! Kya scene hai?",
    "Chalo aaj kuch toofani karte hain!",
    "Mario hazir hai! Chai pilao pehle!",
];

const GRAB_LINES: &[&str] = &[
    "Chor mujhe! Kya kar raha hai?!",
    "Chor mujhe! Neeche rakh bhai!",
    "Oye! Gardan chhod meri, dard hota hai!",
    "Chor mujhe! Kidnap kar raha hai kya?!",
    "Bachao! Koi police bulao re!",
    "Mummy!! Ye mujhe hawa mein uda raha hai!",
    "Haath hata! Mujhe chakkar aa raha hai!",
];

const GRAB_HIGH_LINES: &[&str] = &[
    "Itni upar?! Burj Khalifa dikhayega kya?",
    "Neeche utaar bhai, height se darr lagta hai!",
    "Main koi gubbara hoon kya?! Chor mujhe!",
    "Yahan upar thand lag rahi hai, neeche rakh!",
];

const FALL_LINES: &[&str] = &[
    "Areee! Neeche gir raha hoon!",
    "Bachao! Parachute bhool gaya!",
    "Jai Bajrangbali! Landing hone wali hai!",
];

const WINDOW_LOST_LINES: &[&str] = &[
    "Window band kar di?! Bada dhokha hai!",
    "Arre meri kursi kahan gayi?!",
    "Achanak gayab! Mujhe toh batate bhai!",
];

const LAND_GROUND_LINES: &[&str] = &[
    "Dhadam! Haddi bach gayi!",
    "Safe landing bhai! Taali bajao!",
    "Taskbar pe wapas! Apna ghar best hai!",
];

const LAND_WINDOW_LINES: &[&str] = &[
    "Mast window hai boss, yahin baithunga!",
    "Nayi balcony mil gayi! View badiya hai!",
    "Idhar se sab pe nazar rakhunga main!",
];

const CLICK_COIN_LINES: &[&str] = &[
    "Waah! Ek sikka aur mila!",
    "Oye hoye! Paisa hi paisa hoga!",
    "Hehe, mast click tha bhai!",
    "Aur click kar, ameer banunga!",
    "Arre waah, free ka coin!",
];

const BLOCK_COIN_LINES: &[&str] = &[
    "Tak! Sikka nikal aaya!",
    "Sar pe maara par coin mila!",
    "Loot lo bhai, free maal hai!",
    "Ding ding! Jeb bhar rahi hai!",
    "Ek aur sikka! Chai ke paise ban gaye!",
];

const STAR_POWER_LINES: &[&str] = &[
    "Superstar mode ON! Hatt ja saamne se!",
    "Ab koi rok ke dikhaye mujhe!",
    "Full power boss! Chamak raha hoon!",
    "Disco light ban gaya hoon main!",
    "Aaj toh bhai unstoppable hai!",
];

const PIPE_ENTER_LINES: &[&str] = &[
    "Pipe mein ghus gaya! Bye bye!",
    "Chhupa rustam! Shortcut pakda hai!",
    "Jadoo se gayab ho raha hoon!",
];

const PIPE_EXIT_LINES: &[&str] = &[
    "Tadaaa! Nayi jagah aa gaya!",
    "Teleportation successful boss!",
    "Swagat nahi karoge humara?",
];

const DANCE_LINES: &[&str] = &[
    "Nacho re! DJ wale babu gaana baja!",
    "Aaj toh full party chal rahi hai!",
    "Thumka dekha kya mera?!",
    "Weekend vibes aa gayi bhai!",
    "Balle balle! Thoda chill bhi zaroori hai!",
];

const FIRE_TOSS_LINES: &[&str] = &[
    "Aag laga di! Fireball attack!",
    "Dhishoom! Bach ke rehna!",
    "Mirchi lag gayi kya?!",
    "Garam chai nahi, garam gola le!",
];

const SLEEP_LINES: &[&str] = &[
    "Bas 5 minute aur sone do yaar...",
    "Neend aa rahi hai boss... Zzz",
    "Sapne mein biryani kha raha hoon...",
    "Chadar taan ke so raha hoon, disturb mat karo!",
    "Good night ji, kaam khatam ho toh uthana!",
];

const WAKE_LINES: &[&str] = &[
    "Uth gaya! Chai kahan hai meri?",
    "Subah ho gayi kya? Good morning!",
    "Aankh khul gayi, kya scene hai?",
    "Nayi energy ke saath wapas!",
];

const SIT_CHILL_LINES: &[&str] = &[
    "Thak gaya chalte chalte, thoda aaram!",
    "Chai-samosa break chalta hai kya?",
    "Main yahin baitha hoon, tension mat le!",
    "Badiya kaam kar raha hai tu, lage reh!",
];

const FOLLOW_LINES: &[&str] = &[
    "Ruk ja bhai, itna tez mat bhaag!",
    "Tere peeche hi aa raha hoon!",
    "Mouse mat bhaga yaar, thak jaunga!",
];

const RESET_COINS_LINES: &[&str] = &[
    "Arre! Mere saare sikke le liye?! Tax kat gaya kya?",
];

const VSCODE_LINES: &[&str] = &[
    "VS Code khol liya? Aaj toh pakka bug aayega!",
    "Code likh raha hai ya Ctrl+C Ctrl+V chal raha hai?",
    "Semi-colon bhool mat jaana bhai!",
    "Ek error fix karega, dus naye aayenge!",
    "Production mein push mat kar dena galti se!",
];

const EDITOR_LINES: &[&str] = &[
    "Heavy coding chal rahi hai aaj toh!",
    "Bug dhoondh raha hai ya naya bug bana raha hai?",
    "Save karna mat bhoolna bhai, Ctrl+S daba!",
];

const EXPLORER_LINES: &[&str] = &[
    "File Explorer! Kaunsa hidden folder dhoondh raha hai?",
    "New Folder (47) banane chala hai kya?",
    "Downloads folder saaf kar le bhai, bhar gaya hai!",
    "Koi file mil nahi rahi kya? Mujhse pooch!",
];

const TERMINAL_LINES: &[&str] = &[
    "Hacker ban gaya kya? Kala screen khol liya!",
    "Terminal khula hai! Dhyan se command maarna!",
    "Green text lagake Mr. Robot feel le raha hai!",
    "Ek galat command aur system tata bye-bye!",
];

const YOUTUBE_LINES: &[&str] = &[
    "YouTube khol liya! Kaam gaya tel lene!",
    "Bas ek video bolke 2 ghante gayab mat ho jaana!",
    "Tutorial dekh raha hai ya memes chal rahe hain?",
];

const GITHUB_LINES: &[&str] = &[
    "GitHub pe kya dekh raha hai? Green dots chamka!",
    "Merge conflict aa gaya kya bhai?",
    "Commit message 'fix' mat likh dena bas!",
];

const STACKOVERFLOW_LINES: &[&str] = &[
    "Stack Overflow! Asli coding ab shuru hui!",
    "Wahi 2014 wala answer copy kar raha hai na?",
];

const AI_CHAT_LINES: &[&str] = &[
    "AI se kaam karwa raha hai? Smart banda!",
    "Prompt badiya likhna, sab samajh jata hai ye!",
];

const SOCIAL_LINES: &[&str] = &[
    "Timepass shuru ho gaya bhai ka!",
    "Kaam baad mein, pehle scrolling zaroori hai!",
];

const BROWSER_LINES: &[&str] = &[
    "Browser khola! 50 tab mat khol dena, RAM ro degi!",
    "Chrome RAM kha raha hai aur tu mujhe dekh!",
    "Internet pe aaj kya nayi khujli machi hai?",
    "Incognito toh nahi khol raha na?!",
];

const TASKMGR_LINES: &[&str] = &[
    "Task Manager khola?! Bhai mujhe End Task mat karna!",
    "Main toh sirf 1 MB le raha hoon yaar, Chrome ko band kar!",
    "Dar lag raha hai... meri zindagi tere haath mein hai!",
];

const NOTEPAD_LINES: &[&str] = &[
    "Notepad khola! Kya secret note likh raha hai?",
    "To-do list bana raha hai jo kabhi poori nahi hogi!",
];

const CHAT_LINES: &[&str] = &[
    "Chatting chal rahi hai! Kaam kaun karega?",
    "Meeting hai kya? Mic mute rakhna bhai!",
    "Itni muskaan ke saath kisko message kar raha hai?",
];

const MEDIA_LINES: &[&str] = &[
    "Gaane chal rahe hain! Ek dance toh banta hai!",
    "Full volume kar de bhai, mood ban gaya!",
];

const CALC_LINES: &[&str] = &[
    "2 + 2 bhi Calculator pe check kar raha hai?!",
    "Salary gin raha hai ya mahine ke kharche?",
];

const PAINT_LINES: &[&str] = &[
    "Picasso ban raha hai kya? Meri photo bhi bana de!",
    "Designing chal rahi hai! Colour badiya rakhna!",
];

const OFFICE_LINES: &[&str] = &[
    "Office ka kaam! Excel dekh ke neend aa rahi hai!",
    "PPT bana raha hai? Font bada rakhna boss!",
];

const SETTINGS_LINES: &[&str] = &[
    "Settings chhed raha hai? Kuch bigaad mat dena!",
    "System tune kar raha hai kya bhai?",
];

const GAMING_LINES: &[&str] = &[
    "Game khelne ja raha hai?! Mujhe bhi khila le!",
    "Kaam khatam ho gaya kya? Chalo GG!",
];

const STARTUP_LINES_EN: &[&str] = &[
    "Hey boss! Ready to get some work done?",
    "Mario reporting for duty! Got any coffee?",
    "Let's make today awesome, shall we?",
    "It's-a me, Mario! Let's roll!",
];

const GRAB_LINES_EN: &[&str] = &[
    "Let me go! What are you doing?!",
    "Hey! Put me down, pal!",
    "Whoa! Watch the mustache, let go of me!",
    "Help! Is this a kidnapping?!",
    "Stop! You're making me dizzy!",
    "Mommy!! I'm flying without a cape!",
    "Hands off! That seriously tickles!",
];

const GRAB_HIGH_LINES_EN: &[&str] = &[
    "So high up?! Trying to show me the ISS?",
    "Put me down! I'm afraid of heights!",
    "Am I a balloon to you?! Let me down!",
    "It's freezing up here, take me back down!",
];

const FALL_LINES_EN: &[&str] = &[
    "Whoa! Falling down fast!",
    "Help! I forgot my parachute!",
    "Brace for impact! Incoming Mario!",
];

const WINDOW_LOST_LINES_EN: &[&str] = &[
    "Hey, you closed my window?! Betrayal!",
    "Wait, where did my perch go?!",
    "Vanished! A heads-up would've been nice!",
];

const LAND_GROUND_LINES_EN: &[&str] = &[
    "Oof! Nailed the landing though!",
    "Safe landing! Give me a high five!",
    "Back on the taskbar! Home sweet home!",
];

const LAND_WINDOW_LINES_EN: &[&str] = &[
    "Sweet window, boss! I'll camp right here!",
    "New balcony unlocked! Great view!",
    "Perfect spot to keep an eye on you!",
];

const CLICK_COIN_LINES_EN: &[&str] = &[
    "Nice! Another shiny coin!",
    "Ooh! Cha-ching, baby!",
    "Hehe, great click, buddy!",
    "Keep clicking, I'm getting rich!",
    "Free money! Don't mind if I do!",
];

const BLOCK_COIN_LINES_EN: &[&str] = &[
    "Bonk! Popped a coin right out!",
    "Ow, my head! Totally worth the coin!",
    "Jackpot! Free loot!",
    "Ding ding! Pockets getting heavy!",
    "Another coin! Coffee fund is growing!",
];

const STAR_POWER_LINES_EN: &[&str] = &[
    "Superstar mode ON! Outta my way!",
    "Nobody can stop me now!",
    "Full power, boss! Look at me shine!",
    "I'm basically a walking disco ball!",
    "Unstoppable Mario coming through!",
];

const PIPE_ENTER_LINES_EN: &[&str] = &[
    "Into the warp pipe! Catch ya later!",
    "Secret shortcut unlocked! Peace out!",
    "Disappearing act in progress!",
];

const PIPE_EXIT_LINES_EN: &[&str] = &[
    "Ta-da! Arrived at a brand new spot!",
    "Teleportation complete, boss!",
    "Miss me? I'm back!",
];

const DANCE_LINES_EN: &[&str] = &[
    "Let's dance! Crank up the beats!",
    "Party mode activated!",
    "Check out these sweet dance moves!",
    "Weekend vibes right on your desktop!",
    "Boogie time! Work can wait a sec!",
];

const FIRE_TOSS_LINES_EN: &[&str] = &[
    "Fire in the hole! Fireball!",
    "Kaboom! Better watch out!",
    "Too hot to handle?!",
    "Catch this spicy meatball!",
];

const SLEEP_LINES_EN: &[&str] = &[
    "Just 5 more minutes, please...",
    "Getting sleepy, boss... Zzz",
    "Dreaming about extra-cheese pizza...",
    "Do not disturb, power nap in progress!",
    "Nighty-night, wake me when it's break time!",
];

const WAKE_LINES_EN: &[&str] = &[
    "I'm awake! Where's my espresso?",
    "Rise and shine! What's the plan?",
    "Eyes open! Back in action!",
    "Recharged and ready to go!",
];

const SIT_CHILL_LINES_EN: &[&str] = &[
    "Tired from walking, taking a breather!",
    "Is it snack break time yet?",
    "Just chilling right here, no worries!",
    "You're doing great, keep it up!",
];

const FOLLOW_LINES_EN: &[&str] = &[
    "Hold up! Stop moving so fast!",
    "Right behind your cursor!",
    "Slow that mouse down, I'm gonna tire out!",
];

const RESET_COINS_LINES_EN: &[&str] = &[
    "Hey! You took all my coins?! Tax day already?!",
];

const VSCODE_LINES_EN: &[&str] = &[
    "Opened VS Code? Definitely finding a bug today!",
    "Writing real code or copy-pasting again?",
    "Don't forget that missing semicolon!",
    "Fix one bug, spawn ten more!",
    "Please don't push straight to production!",
];

const EDITOR_LINES_EN: &[&str] = &[
    "Heavy coding session kicking off!",
    "Hunting bugs or creating fresh ones?",
    "Don't forget to hit Ctrl+S!",
];

const EXPLORER_LINES_EN: &[&str] = &[
    "File Explorer! Searching for a secret folder?",
    "Making 'New Folder (47)' again?",
    "Clean out that Downloads folder sometime!",
    "Lost a file? Maybe ask me next time!",
];

const TERMINAL_LINES_EN: &[&str] = &[
    "Feeling like a hacker in that dark terminal?",
    "Terminal's open! Careful with those commands!",
    "Green text on black: full Mr. Robot vibes!",
    "One wrong command and poof goes the system!",
];

const YOUTUBE_LINES_EN: &[&str] = &[
    "YouTube is open! Productivity just left the chat!",
    "Sure, 'just one video'... see you in 2 hours!",
    "Is this a coding tutorial or funny memes?",
];

const GITHUB_LINES_EN: &[&str] = &[
    "Checking GitHub? Keep those green squares coming!",
    "Uh oh, did you hit a merge conflict?",
    "Please don't write 'fix' as the commit message!",
];

const STACKOVERFLOW_LINES_EN: &[&str] = &[
    "Stack Overflow! Now the real coding begins!",
    "Copying that 2014 accepted answer, aren't you?",
];

const AI_CHAT_LINES_EN: &[&str] = &[
    "Letting AI do the heavy lifting? Smart move!",
    "Write a clear prompt, it'll figure it out!",
];

const SOCIAL_LINES_EN: &[&str] = &[
    "Break time scrolling officially started!",
    "Work later, endless scrolling now!",
];

const BROWSER_LINES_EN: &[&str] = &[
    "Browser open! Don't open 50 tabs, save the RAM!",
    "Chrome is eating your RAM while I'm watching!",
    "Exploring the depths of the internet again?",
    "Wait... that's not Incognito mode, is it?!",
];

const TASKMGR_LINES_EN: &[&str] = &[
    "Task Manager?! Please don't End Task me!",
    "I'm only using 1 MB of RAM, kill Chrome instead!",
    "Sweating bullets here... my life is in your hands!",
];

const NOTEPAD_LINES_EN: &[&str] = &[
    "Notepad! Jotting down top-secret plans?",
    "Making another to-do list we'll never finish!",
];

const CHAT_LINES_EN: &[&str] = &[
    "Chatting away! Who's gonna do the work?",
    "In a meeting? Don't forget to mute your mic!",
    "Why are you smiling at your screen like that?",
];

const MEDIA_LINES_EN: &[&str] = &[
    "Tunes are playing! Time for a quick dance!",
    "Turn it up, boss! Great vibes!",
];

const CALC_LINES_EN: &[&str] = &[
    "Checking 2 + 2 on the Calculator again?!",
    "Counting payday or monthly bills?",
];

const PAINT_LINES_EN: &[&str] = &[
    "Channeling your inner Picasso? Draw me next!",
    "Design time! Pick some awesome colors!",
];

const OFFICE_LINES_EN: &[&str] = &[
    "Office work! Spreadsheets are making me sleepy!",
    "Building slides? Keep the font nice and big!",
];

const SETTINGS_LINES_EN: &[&str] = &[
    "Tweaking Settings? Don't break anything!",
    "Tuning up the PC today?",
];

const GAMING_LINES_EN: &[&str] = &[
    "Gaming time?! Count me in, Player 2!",
    "Work's done? Let's go, GG!",
];

pub fn pick_comment(
    event: CommentEvent,
    lang: CommentLang,
    rng: u32,
    last_text: Option<&str>,
) -> &'static str {
    let use_english = matches!(lang, CommentLang::English);

    if use_english {
        let lines: &[&str] = match event {
            CommentEvent::Startup => STARTUP_LINES_EN,
            CommentEvent::Grab => {
                if !last_text.is_some_and(|t| GRAB_LINES_EN.contains(&t) || GRAB_LINES.contains(&t))
                {
                    return GRAB_LINES_EN[(rng as usize) % 2];
                }
                GRAB_LINES_EN
            }
            CommentEvent::GrabHigh => GRAB_HIGH_LINES_EN,
            CommentEvent::Fall => FALL_LINES_EN,
            CommentEvent::WindowLost => WINDOW_LOST_LINES_EN,
            CommentEvent::LandGround => LAND_GROUND_LINES_EN,
            CommentEvent::LandWindow => LAND_WINDOW_LINES_EN,
            CommentEvent::ClickCoin => CLICK_COIN_LINES_EN,
            CommentEvent::BlockCoin => BLOCK_COIN_LINES_EN,
            CommentEvent::StarPower => STAR_POWER_LINES_EN,
            CommentEvent::PipeEnter => PIPE_ENTER_LINES_EN,
            CommentEvent::PipeExit => PIPE_EXIT_LINES_EN,
            CommentEvent::Dance => DANCE_LINES_EN,
            CommentEvent::FireToss => FIRE_TOSS_LINES_EN,
            CommentEvent::Sleep => SLEEP_LINES_EN,
            CommentEvent::WakeUp => WAKE_LINES_EN,
            CommentEvent::SitChill => SIT_CHILL_LINES_EN,
            CommentEvent::FollowCursor => FOLLOW_LINES_EN,
            CommentEvent::ResetCoins => RESET_COINS_LINES_EN,
            CommentEvent::CostumeChange(idx) => {
                return match idx {
                    1 => "Dark mode ON! Looking like a cool villain?",
                    2 => "Went green like Luigi! Fresh look!",
                    3 => "White suit! Am I going to a wedding?",
                    4 => "Pure gold! Feeling like a VIP!",
                    _ => "Back in the OG red cap!",
                };
            }
            CommentEvent::SizeChange(idx) => {
                return match idx {
                    0 => "Tiny Mario mode! Pocket-sized!",
                    2 => "Mega Mario! Giant mode activated!",
                    _ => "Perfect size, looking sharp!",
                };
            }
            CommentEvent::AppOpened(app) => match app {
                AppKind::VsCode => VSCODE_LINES_EN,
                AppKind::CodeEditor => EDITOR_LINES_EN,
                AppKind::FileExplorer => EXPLORER_LINES_EN,
                AppKind::Terminal => TERMINAL_LINES_EN,
                AppKind::YouTube => YOUTUBE_LINES_EN,
                AppKind::GitHub => GITHUB_LINES_EN,
                AppKind::StackOverflow => STACKOVERFLOW_LINES_EN,
                AppKind::AiChat => AI_CHAT_LINES_EN,
                AppKind::SocialMedia => SOCIAL_LINES_EN,
                AppKind::Browser => BROWSER_LINES_EN,
                AppKind::TaskManager => TASKMGR_LINES_EN,
                AppKind::Notepad => NOTEPAD_LINES_EN,
                AppKind::Chat => CHAT_LINES_EN,
                AppKind::Media => MEDIA_LINES_EN,
                AppKind::Calculator => CALC_LINES_EN,
                AppKind::Paint => PAINT_LINES_EN,
                AppKind::Office => OFFICE_LINES_EN,
                AppKind::Settings => SETTINGS_LINES_EN,
                AppKind::Gaming => GAMING_LINES_EN,
            },
        };

        if lines.len() == 1 {
            return lines[0];
        }
        let idx = (rng as usize) % lines.len();
        return if Some(lines[idx]) == last_text {
            lines[(idx + 1) % lines.len()]
        } else {
            lines[idx]
        };
    }

    let lines: &[&str] = match event {
        CommentEvent::Startup => STARTUP_LINES,
        CommentEvent::Grab => {
            // Ensure the signature "Chor mujhe!" line shows immediately on the first grab
            // when the user wasn't already reading another grab line.
            if !last_text.is_some_and(|t| GRAB_LINES.contains(&t) || GRAB_LINES_EN.contains(&t)) {
                return GRAB_LINES[(rng as usize) % 2];
            }
            GRAB_LINES
        }
        CommentEvent::GrabHigh => GRAB_HIGH_LINES,
        CommentEvent::Fall => FALL_LINES,
        CommentEvent::WindowLost => WINDOW_LOST_LINES,
        CommentEvent::LandGround => LAND_GROUND_LINES,
        CommentEvent::LandWindow => LAND_WINDOW_LINES,
        CommentEvent::ClickCoin => CLICK_COIN_LINES,
        CommentEvent::BlockCoin => BLOCK_COIN_LINES,
        CommentEvent::StarPower => STAR_POWER_LINES,
        CommentEvent::PipeEnter => PIPE_ENTER_LINES,
        CommentEvent::PipeExit => PIPE_EXIT_LINES,
        CommentEvent::Dance => DANCE_LINES,
        CommentEvent::FireToss => FIRE_TOSS_LINES,
        CommentEvent::Sleep => SLEEP_LINES,
        CommentEvent::WakeUp => WAKE_LINES,
        CommentEvent::SitChill => SIT_CHILL_LINES,
        CommentEvent::FollowCursor => FOLLOW_LINES,
        CommentEvent::ResetCoins => RESET_COINS_LINES,
        CommentEvent::CostumeChange(idx) => {
            return match idx {
                1 => "Dark mode ON! Villain lag raha hoon na?",
                2 => "Luigi ban gaya! Hari bhari look!",
                3 => "Safed suit! Shaadi mein jaana hai kya?",
                4 => "Sona hi sona! Full VIP look!",
                _ => "OG Laal topi wapas aa gayi!",
            };
        }
        CommentEvent::SizeChange(idx) => {
            return match idx {
                0 => "Chhotu Mario ban gaya main!",
                2 => "Bada bhai aa gaya! Bahubali mode!",
                _ => "Perfect size bhai, mast lag raha hoon!",
            };
        }
        CommentEvent::AppOpened(app) => match app {
            AppKind::VsCode => VSCODE_LINES,
            AppKind::CodeEditor => EDITOR_LINES,
            AppKind::FileExplorer => EXPLORER_LINES,
            AppKind::Terminal => TERMINAL_LINES,
            AppKind::YouTube => YOUTUBE_LINES,
            AppKind::GitHub => GITHUB_LINES,
            AppKind::StackOverflow => STACKOVERFLOW_LINES,
            AppKind::AiChat => AI_CHAT_LINES,
            AppKind::SocialMedia => SOCIAL_LINES,
            AppKind::Browser => BROWSER_LINES,
            AppKind::TaskManager => TASKMGR_LINES,
            AppKind::Notepad => NOTEPAD_LINES,
            AppKind::Chat => CHAT_LINES,
            AppKind::Media => MEDIA_LINES,
            AppKind::Calculator => CALC_LINES,
            AppKind::Paint => PAINT_LINES,
            AppKind::Office => OFFICE_LINES,
            AppKind::Settings => SETTINGS_LINES,
            AppKind::Gaming => GAMING_LINES,
        },
    };

    if lines.len() == 1 {
        return lines[0];
    }
    let idx = (rng as usize) % lines.len();
    if Some(lines[idx]) == last_text {
        lines[(idx + 1) % lines.len()]
    } else {
        lines[idx]
    }
}

#[inline]
fn contains_ascii_icase(haystack: &str, needle: &str) -> bool {
    let hb = haystack.as_bytes();
    let nb = needle.as_bytes();
    if nb.is_empty() {
        return true;
    }
    if hb.len() < nb.len() {
        return false;
    }
    hb.windows(nb.len()).any(|w| w.eq_ignore_ascii_case(nb))
}

#[inline]
fn eq_ascii_icase(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

pub fn is_shell_or_ignored_window(class_name: &str, title: &str) -> bool {
    if title.is_empty() {
        return true;
    }
    eq_ascii_icase(class_name, "Progman")
        || eq_ascii_icase(class_name, "WorkerW")
        || eq_ascii_icase(class_name, "Shell_TrayWnd")
        || eq_ascii_icase(class_name, "Shell_SecondaryTrayWnd")
        || eq_ascii_icase(class_name, "NotifyIconOverflowWindow")
        || eq_ascii_icase(class_name, "TopLevelWindowForOverflowXamlIsland")
        || eq_ascii_icase(class_name, "MultitaskingViewFrame")
        || eq_ascii_icase(class_name, "TaskListThumbnailWnd")
        || eq_ascii_icase(class_name, "ForegroundStaging")
        || eq_ascii_icase(class_name, "Windows.UI.Core.CoreWindow")
}

/// Classifies a foreground window using its executable filename, Win32 class name, and title.
pub fn classify_window(exe_name: &str, class_name: &str, title: &str) -> Option<AppKind> {
    if is_shell_or_ignored_window(class_name, title) {
        return None;
    }

    // File Explorer windows always use CabinetWClass / ExploreWClass (whereas desktop & taskbar use Progman/Shell_TrayWnd).
    if eq_ascii_icase(class_name, "CabinetWClass") || eq_ascii_icase(class_name, "ExploreWClass") {
        return Some(AppKind::FileExplorer);
    }

    // VS Code & code editors
    if eq_ascii_icase(exe_name, "code.exe")
        || eq_ascii_icase(exe_name, "code - insiders.exe")
        || eq_ascii_icase(exe_name, "vscodium.exe")
        || contains_ascii_icase(title, "Visual Studio Code")
    {
        return Some(AppKind::VsCode);
    }

    if eq_ascii_icase(exe_name, "cursor.exe")
        || eq_ascii_icase(exe_name, "windsurf.exe")
        || eq_ascii_icase(exe_name, "antigravity.exe")
        || eq_ascii_icase(exe_name, "devenv.exe")
        || eq_ascii_icase(exe_name, "idea64.exe")
        || eq_ascii_icase(exe_name, "pycharm64.exe")
        || eq_ascii_icase(exe_name, "clion64.exe")
        || eq_ascii_icase(exe_name, "rustrover64.exe")
        || eq_ascii_icase(exe_name, "goland64.exe")
        || eq_ascii_icase(exe_name, "webstorm64.exe")
        || eq_ascii_icase(exe_name, "sublime_text.exe")
        || eq_ascii_icase(exe_name, "zed.exe")
        || eq_ascii_icase(exe_name, "neovide.exe")
    {
        return Some(AppKind::CodeEditor);
    }

    if eq_ascii_icase(exe_name, "windowsterminal.exe")
        || eq_ascii_icase(exe_name, "cmd.exe")
        || eq_ascii_icase(exe_name, "powershell.exe")
        || eq_ascii_icase(exe_name, "pwsh.exe")
        || eq_ascii_icase(exe_name, "conhost.exe")
        || eq_ascii_icase(exe_name, "mintty.exe")
        || eq_ascii_icase(exe_name, "wezterm-gui.exe")
        || eq_ascii_icase(exe_name, "alacritty.exe")
        || eq_ascii_icase(exe_name, "kitty.exe")
        || eq_ascii_icase(class_name, "CASCADIA_HOSTING_WINDOW_CLASS")
        || eq_ascii_icase(class_name, "ConsoleWindowClass")
    {
        return Some(AppKind::Terminal);
    }

    if eq_ascii_icase(exe_name, "taskmgr.exe") || eq_ascii_icase(class_name, "TaskManagerWindow") {
        return Some(AppKind::TaskManager);
    }

    if eq_ascii_icase(exe_name, "notepad.exe")
        || eq_ascii_icase(exe_name, "notepad++.exe")
        || eq_ascii_icase(class_name, "Notepad")
    {
        return Some(AppKind::Notepad);
    }

    // Browsers (with title-aware easter eggs)
    if eq_ascii_icase(exe_name, "chrome.exe")
        || eq_ascii_icase(exe_name, "msedge.exe")
        || eq_ascii_icase(exe_name, "firefox.exe")
        || eq_ascii_icase(exe_name, "brave.exe")
        || eq_ascii_icase(exe_name, "opera.exe")
        || eq_ascii_icase(exe_name, "vivaldi.exe")
        || eq_ascii_icase(exe_name, "arc.exe")
        || eq_ascii_icase(exe_name, "waterfox.exe")
    {
        if contains_ascii_icase(title, "youtube") {
            return Some(AppKind::YouTube);
        }
        if contains_ascii_icase(title, "github") {
            return Some(AppKind::GitHub);
        }
        if contains_ascii_icase(title, "stack overflow") || contains_ascii_icase(title, "stackoverflow")
        {
            return Some(AppKind::StackOverflow);
        }
        if contains_ascii_icase(title, "chatgpt")
            || contains_ascii_icase(title, "claude")
            || contains_ascii_icase(title, "gemini")
            || contains_ascii_icase(title, "perplexity")
        {
            return Some(AppKind::AiChat);
        }
        if contains_ascii_icase(title, "whatsapp")
            || contains_ascii_icase(title, "instagram")
            || contains_ascii_icase(title, "reddit")
        {
            return Some(AppKind::SocialMedia);
        }
        return Some(AppKind::Browser);
    }

    if eq_ascii_icase(exe_name, "discord.exe")
        || eq_ascii_icase(exe_name, "slack.exe")
        || eq_ascii_icase(exe_name, "whatsapp.exe")
        || eq_ascii_icase(exe_name, "whatsapp.root.exe")
        || eq_ascii_icase(exe_name, "ms-teams.exe")
        || eq_ascii_icase(exe_name, "teams.exe")
        || eq_ascii_icase(exe_name, "telegram.exe")
    {
        return Some(AppKind::Chat);
    }

    if eq_ascii_icase(exe_name, "spotify.exe")
        || eq_ascii_icase(exe_name, "vlc.exe")
        || eq_ascii_icase(exe_name, "wmplayer.exe")
        || eq_ascii_icase(exe_name, "potplayermini64.exe")
    {
        return Some(AppKind::Media);
    }

    if eq_ascii_icase(exe_name, "calculatorapp.exe") || eq_ascii_icase(exe_name, "calc.exe") {
        return Some(AppKind::Calculator);
    }

    if eq_ascii_icase(exe_name, "mspaint.exe")
        || eq_ascii_icase(exe_name, "photoshop.exe")
        || eq_ascii_icase(exe_name, "figma.exe")
    {
        return Some(AppKind::Paint);
    }

    if eq_ascii_icase(exe_name, "winword.exe")
        || eq_ascii_icase(exe_name, "excel.exe")
        || eq_ascii_icase(exe_name, "powerpnt.exe")
        || eq_ascii_icase(exe_name, "onenote.exe")
    {
        return Some(AppKind::Office);
    }

    if eq_ascii_icase(exe_name, "systemsettings.exe") || eq_ascii_icase(exe_name, "control.exe") {
        return Some(AppKind::Settings);
    }

    if eq_ascii_icase(exe_name, "steam.exe")
        || eq_ascii_icase(exe_name, "steamwebhelper.exe")
        || eq_ascii_icase(exe_name, "epicgameslauncher.exe")
        || eq_ascii_icase(exe_name, "riotclientservices.exe")
    {
        return Some(AppKind::Gaming);
    }

    // UWP windows hosted via ApplicationFrameHost.exe (Calculator, Settings, etc.)
    if eq_ascii_icase(exe_name, "applicationframehost.exe")
        || eq_ascii_icase(class_name, "ApplicationFrameWindow")
    {
        if contains_ascii_icase(title, "Calculator") {
            return Some(AppKind::Calculator);
        }
        if contains_ascii_icase(title, "Settings") {
            return Some(AppKind::Settings);
        }
        if contains_ascii_icase(title, "Paint") {
            return Some(AppKind::Paint);
        }
        if contains_ascii_icase(title, "Media Player") {
            return Some(AppKind::Media);
        }
    }

    None
}

fn decode_utf16_into<'a>(wide: &[u16], out: &'a mut [u8]) -> &'a str {
    let mut n = 0usize;
    for decoded in char::decode_utf16(wide.iter().copied()) {
        let ch = decoded.unwrap_or(' ');
        let mut tmp = [0u8; 4];
        let s = ch.encode_utf8(&mut tmp);
        let bytes = s.as_bytes();
        if n + bytes.len() > out.len() {
            break;
        }
        out[n..n + bytes.len()].copy_from_slice(bytes);
        n += bytes.len();
    }
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

pub fn detect_window_app(hwnd: HWND) -> Option<AppKind> {
    if hwnd == 0 {
        return None;
    }
    unsafe {
        let mut cls_w = [0u16; 64];
        let cls_len = GetClassNameW(hwnd, cls_w.as_mut_ptr(), cls_w.len() as i32).max(0) as usize;

        let mut title_w = [0u16; 192];
        let title_len =
            GetWindowTextW(hwnd, title_w.as_mut_ptr(), title_w.len() as i32).max(0) as usize;

        let mut exe_w = [0u16; 260];
        let mut exe_start = 0usize;
        let mut exe_end = 0usize;
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != 0 {
            let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
            if hproc != 0 {
                let mut len = exe_w.len() as DWORD;
                if QueryFullProcessImageNameW(hproc, 0, exe_w.as_mut_ptr(), &mut len) != FALSE {
                    exe_end = (len as usize).min(exe_w.len());
                    for i in (0..exe_end).rev() {
                        if exe_w[i] == b'\\' as u16 || exe_w[i] == b'/' as u16 {
                            exe_start = i + 1;
                            break;
                        }
                    }
                }
                CloseHandle(hproc);
            }
        }

        let mut cls_buf = [0u8; 96];
        let mut title_buf = [0u8; 256];
        let mut exe_buf = [0u8; 96];
        let class_name = decode_utf16_into(&cls_w[..cls_len.min(cls_w.len())], &mut cls_buf);
        let title = decode_utf16_into(&title_w[..title_len.min(title_w.len())], &mut title_buf);
        let exe_name = decode_utf16_into(&exe_w[exe_start..exe_end], &mut exe_buf);

        classify_window(exe_name, class_name, title)
    }
}

pub struct AppMonitor {
    last_fg_hwnd: HWND,
    last_kind: Option<AppKind>,
    last_comment_ms: u64,
    last_app_ms: [u64; AppKind::COUNT],
    startup_ms: u64,
}

impl AppMonitor {
    pub fn new(now_ms: u64, initial_fg: HWND, self_hwnd: HWND, bubble_hwnd: HWND) -> Self {
        let seeded = if initial_fg != 0 && initial_fg != self_hwnd && initial_fg != bubble_hwnd {
            initial_fg
        } else {
            0
        };
        Self {
            last_fg_hwnd: seeded,
            last_kind: None,
            last_comment_ms: 0,
            last_app_ms: [0; AppKind::COUNT],
            startup_ms: now_ms,
        }
    }

    /// Evaluates the current foreground window and returns an `AppKind` when Mario should comment.
    pub fn poll(
        &mut self,
        now_ms: u64,
        fg_hwnd: HWND,
        self_hwnd: HWND,
        bubble_hwnd: HWND,
    ) -> Option<AppKind> {
        if fg_hwnd == 0 || fg_hwnd == self_hwnd || fg_hwnd == bubble_hwnd {
            return None;
        }
        let kind = detect_window_app(fg_hwnd)?;
        self.poll_kind(now_ms, fg_hwnd, kind)
    }

    pub fn poll_kind(&mut self, now_ms: u64, fg_hwnd: HWND, kind: AppKind) -> Option<AppKind> {
        let hwnd_changed = fg_hwnd != self.last_fg_hwnd;
        let kind_changed = Some(kind) != self.last_kind;

        // Avoid reacting only when switching back to a plain Browser after closing a YouTube tab.
        let subtab_upgrade = !hwnd_changed
            && kind_changed
            && matches!(
                kind,
                AppKind::YouTube
                    | AppKind::GitHub
                    | AppKind::StackOverflow
                    | AppKind::AiChat
                    | AppKind::SocialMedia
            );

        if !hwnd_changed && !subtab_upgrade {
            return None;
        }

        // Give the startup greeting a couple seconds to breathe before reacting to open apps.
        if now_ms.saturating_sub(self.startup_ms) < 2500 {
            return None;
        }

        // Prevent rapid spam when Alt-Tabbing quickly, while still allowing fast switches between different apps.
        if self.last_comment_ms != 0 && now_ms.saturating_sub(self.last_comment_ms) < 2500 {
            return None;
        }

        self.last_fg_hwnd = fg_hwnd;
        self.last_kind = Some(kind);

        let prev_kind_ms = self.last_app_ms[kind.index()];
        if prev_kind_ms != 0 && now_ms.saturating_sub(prev_kind_ms) < 40_000 {
            return None;
        }

        self.last_comment_ms = now_ms;
        self.last_app_ms[kind.index()] = now_ms;
        Some(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_vscode_explorer_and_common_apps() {
        assert_eq!(
            classify_window("Code.exe", "Chrome_WidgetWin_1", "main.rs - Visual Studio Code"),
            Some(AppKind::VsCode)
        );
        assert_eq!(
            classify_window("explorer.exe", "CabinetWClass", "Downloads - File Explorer"),
            Some(AppKind::FileExplorer)
        );
        // Desktop & Taskbar belong to explorer.exe too, but must be ignored!
        assert_eq!(
            classify_window("explorer.exe", "Shell_TrayWnd", "Taskbar"),
            None
        );
        assert_eq!(
            classify_window("explorer.exe", "Progman", "Program Manager"),
            None
        );
        assert_eq!(
            classify_window("WindowsTerminal.exe", "CASCADIA_HOSTING_WINDOW_CLASS", "PowerShell"),
            Some(AppKind::Terminal)
        );
        assert_eq!(
            classify_window(
                "chrome.exe",
                "Chrome_WidgetWin_1",
                "Funny Cat Videos - YouTube - Google Chrome"
            ),
            Some(AppKind::YouTube)
        );
        assert_eq!(
            classify_window("chrome.exe", "Chrome_WidgetWin_1", "New Tab - Google Chrome"),
            Some(AppKind::Browser)
        );
        assert_eq!(
            classify_window("Taskmgr.exe", "TaskManagerWindow", "Task Manager"),
            Some(AppKind::TaskManager)
        );
        assert_eq!(
            classify_window("ApplicationFrameHost.exe", "ApplicationFrameWindow", "Calculator"),
            Some(AppKind::Calculator)
        );
    }

    #[test]
    fn grab_comment_starts_with_chor_mujhe_and_avoids_immediate_repeat() {
        let first = pick_comment(CommentEvent::Grab, CommentLang::Hindi, 0, None);
        assert!(first.to_ascii_lowercase().contains("chor mujhe"));

        let second = pick_comment(CommentEvent::Grab, CommentLang::Hindi, 0, Some(first));
        assert_ne!(second, first);

        let en_first = pick_comment(CommentEvent::Grab, CommentLang::English, 0, None);
        assert!(GRAB_LINES_EN.contains(&en_first));

        let en_vs = pick_comment(
            CommentEvent::AppOpened(AppKind::VsCode),
            CommentLang::English,
            0,
            None,
        );
        assert!(VSCODE_LINES_EN.contains(&en_vs));
    }

    #[test]
    fn app_monitor_enforces_cooldowns_and_catches_switches() {
        let mut mon = AppMonitor::new(1000, 10, 1, 2);
        // During startup grace period (< 3500)
        assert_eq!(mon.poll_kind(2000, 20, AppKind::VsCode), None);
        // Once grace period ends, triggers on VS Code even if user already switched to it!
        assert_eq!(mon.poll_kind(4000, 20, AppKind::VsCode), Some(AppKind::VsCode));
        // Too soon after VS Code (< 2500ms global cooldown)
        assert_eq!(mon.poll_kind(5000, 30, AppKind::FileExplorer), None);
        // After global cooldown, File Explorer triggers!
        assert_eq!(
            mon.poll_kind(7000, 30, AppKind::FileExplorer),
            Some(AppKind::FileExplorer)
        );
        // Switching back to VS Code within 40s does not repeat
        assert_eq!(mon.poll_kind(12000, 20, AppKind::VsCode), None);
        // Staying continuously in VS Code across the 40s mark does not randomly pop up
        assert_eq!(mon.poll_kind(46000, 20, AppKind::VsCode), None);
        // Switching to File Explorer and back to VS Code after 40s triggers again
        assert_eq!(
            mon.poll_kind(48000, 30, AppKind::FileExplorer),
            Some(AppKind::FileExplorer)
        );
        assert_eq!(mon.poll_kind(51000, 20, AppKind::VsCode), Some(AppKind::VsCode));
    }
}
