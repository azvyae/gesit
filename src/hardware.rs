//! What this computer can run: its processor, its memory and its graphics
//! cards, and for each of the larger models whether it fits (`fits`).
//!
//! The larger models are offered only where they fit: on a Mac with Apple
//! silicon of the M3 generation or newer and enough memory, or with an NVIDIA
//! graphics card that has enough memory of its own. Elsewhere they are not
//! shown at all.
//!
//! The description (`Machine`) and the rule are plain values and functions,
//! tested here. Reading the machine is thin, with the tools each system has
//! and without asking for any rights: `/proc` and `/sys` on Linux, `sysctl` on
//! macOS, a fixed PowerShell line on Windows, and `nvidia-smi` where it is
//! installed. A parser for another system is compiled for that system and for
//! the tests, with what that system prints written down beside it.

use std::sync::OnceLock;

/// Who made a graphics card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Maker {
    Nvidia,
    Amd,
    Intel,
    Other,
}

/// A graphics card, as the system names it.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub name: String,
    pub maker: Maker,
    /// Its own memory in bytes, where something says how much.
    pub memory: Option<u64>,
}

impl Card {
    pub fn new(name: &str, memory: Option<u64>) -> Self {
        Self {
            name: name.trim().to_string(),
            maker: maker_of(name),
            memory,
        }
    }
}

/// The maker in a card's name.
pub fn maker_of(name: &str) -> Maker {
    let name = name.to_ascii_lowercase();
    if name.contains("nvidia") || name.contains("geforce") || name.contains("quadro") {
        Maker::Nvidia
    } else if name.contains("amd") || name.contains("radeon") {
        Maker::Amd
    } else if name.contains("intel") {
        Maker::Intel
    } else {
        Maker::Other
    }
}

/// Apple silicon: its generation (3 for an M3 Pro) and the rest of its name.
#[derive(Debug, Clone, PartialEq)]
pub struct AppleChip {
    pub generation: u32,
    /// "Pro", "Max", "Ultra", or nothing.
    pub tier: String,
}

/// What this computer is, as far as the larger models care.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// The processor's name, as the system gives it.
    pub processor: String,
    /// Apple silicon, on a Mac that has it.
    pub apple: Option<AppleChip>,
    pub cards: Vec<Card>,
    /// The memory of the whole computer in bytes; on Apple silicon the
    /// graphics share it.
    pub memory: u64,
    /// An NVIDIA card was seen but nothing said how much memory it has.
    pub unsized_nvidia: bool,
}

const GIB: u64 = 1 << 30;

impl Machine {
    /// This computer, read once.
    pub fn here() -> &'static Machine {
        static HERE: OnceLock<Machine> = OnceLock::new();
        HERE.get_or_init(read)
    }

    /// A strong computer that does not exist, for pictures of the settings
    /// window with the larger choices in it.
    pub fn pictured() -> Machine {
        Machine {
            processor: "AMD Ryzen 9 7950X 16-Core Processor".into(),
            apple: None,
            cards: vec![Card::new(
                "NVIDIA GeForce RTX 4090",
                Some(24_564 * (1 << 20)),
            )],
            memory: 64 * GIB,
            unsized_nvidia: false,
        }
    }

    /// The most memory one NVIDIA card has.
    fn nvidia_memory(&self) -> Option<u64> {
        self.cards
            .iter()
            .filter(|card| card.maker == Maker::Nvidia)
            .filter_map(|card| card.memory)
            .max()
    }

    /// One line about it, for `gesit doctor` and the reasons in `Fit`.
    pub fn summary(&self) -> String {
        let processor = match &self.apple {
            Some(chip) if chip.tier.is_empty() => format!("Apple M{}", chip.generation),
            Some(chip) => format!("Apple M{} {}", chip.generation, chip.tier),
            None if self.processor.is_empty() => "an unknown processor".into(),
            None => self.processor.clone(),
        };
        let mut parts = vec![processor, format!("{} of memory", gb(self.memory))];
        for card in &self.cards {
            parts.push(match card.memory {
                Some(memory) => format!("{} with {}", card.name, gb(memory)),
                None => card.name.clone(),
            });
        }
        parts.join(", ")
    }
}

/// Memory the way it is sold: in whole gigabytes of 2^30 bytes.
pub fn gb(bytes: u64) -> String {
    format!("{} GB", (bytes + GIB / 2) / GIB)
}

// --- What a model needs ---------------------------------------------------------

/// What one larger model asks of the computer. Each model's numbers come from
/// the size of its files and what llama.cpp's server holds beside them
/// (`bytes`, written down where the model is), and are checked against that
/// by a test: a graphics card has to hold it all with a tenth and half a
/// gigabyte to spare; on a Mac the graphics may use about two thirds of the
/// memory (Metal's own limit), which has to hold the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Need {
    /// The model's files and what its server holds beside them, in bytes.
    pub bytes: u64,
    /// The least memory an NVIDIA card must have, in GB as cards are sold.
    pub card_gb: u64,
    /// The least memory a Mac with an M3 or newer must have.
    pub mac_gb: u64,
}

/// What the graphics have to hold for a model of `bytes`: everything, with a
/// tenth and half a gigabyte more for the system and the desktop.
#[cfg(test)]
pub fn with_room(bytes: u64) -> u64 {
    bytes + bytes / 10 + GIB / 2
}

/// Reported sizes are a little under the sold ones (an RTX 4090 says
/// 24564 MiB): this much less still counts.
fn counts_as(gb: u64) -> u64 {
    gb * GIB / 100 * 97
}

impl Need {
    /// Whether the two limits cover the bytes, by the rule above.
    #[cfg(test)]
    pub fn is_sound(&self) -> bool {
        let room = with_room(self.bytes);
        counts_as(self.card_gb) >= room && counts_as(self.mac_gb) / 3 * 2 >= room
    }

    /// The demand in words.
    pub fn words(&self) -> String {
        format!(
            "an NVIDIA graphics card with {} GB of memory or more, or a Mac with an M3 chip or newer and {} GB of memory or more",
            self.card_gb, self.mac_gb
        )
    }
}

/// Whether a model fits this computer.
#[derive(Debug, Clone, PartialEq)]
pub enum Fit {
    Yes,
    /// It does not, and why, in words.
    No(String),
}

impl Fit {
    pub fn yes(&self) -> bool {
        *self == Fit::Yes
    }
}

/// Whether `title`, which needs `need`, can run on `machine`.
pub fn fits(title: &str, need: &Need, machine: &Machine) -> Fit {
    let card = machine
        .nvidia_memory()
        .is_some_and(|memory| memory >= counts_as(need.card_gb));
    let mac = machine
        .apple
        .as_ref()
        .is_some_and(|chip| chip.generation >= 3)
        && machine.memory >= counts_as(need.mac_gb);
    if card || mac {
        return Fit::Yes;
    }
    let mut why = format!(
        "{title} needs {}. This computer has {}.",
        need.words(),
        machine.summary()
    );
    if machine.unsized_nvidia {
        why.push_str(" Its NVIDIA card did not say how much memory it has: nvidia-smi, which tells, is not installed or did not answer.");
    }
    Fit::No(why)
}

// --- Reading it -----------------------------------------------------------------

/// What a program prints, or nothing when it cannot be run.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn output_of(program: &str, args: &[&str]) -> String {
    use crate::os::Quiet;
    std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .quiet()
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

/// What `nvidia-smi` is asked: each card's name and memory, one per line.
#[cfg(any(target_os = "linux", windows))]
const NVIDIA_QUERY: [&str; 2] = [
    "--query-gpu=name,memory.total",
    "--format=csv,noheader,nounits",
];

/// The cards in what `nvidia-smi` printed for [`NVIDIA_QUERY`]: a name and
/// the memory in MiB on each line. "[N/A]" or an empty answer counts as not
/// known.
#[cfg(any(target_os = "linux", windows, test))]
pub fn nvidia_cards(printed: &str) -> Vec<Card> {
    printed
        .lines()
        .filter_map(|line| {
            let (name, memory) = line.rsplit_once(',')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            let mib = memory
                .trim()
                .trim_end_matches("MiB")
                .trim()
                .parse::<u64>()
                .ok();
            let mut card = Card::new(name, mib.map(|mib| mib << 20));
            // Whatever it calls itself, nvidia-smi only lists its own.
            card.maker = Maker::Nvidia;
            Some(card)
        })
        .collect()
}

/// `MemTotal` in `/proc/meminfo`, in bytes.
#[cfg(any(target_os = "linux", test))]
pub fn meminfo_total(text: &str) -> Option<u64> {
    let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

/// The processor's name in `/proc/cpuinfo`: "model name" on a PC, "Model"
/// or "Hardware" on some ARM boards.
#[cfg(any(target_os = "linux", test))]
pub fn cpuinfo_model(text: &str) -> Option<String> {
    ["model name", "Model", "Hardware"].iter().find_map(|key| {
        text.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name.trim() == *key && !value.trim().is_empty()).then(|| value.trim().to_string())
        })
    })
}

/// A card in `/sys/class/drm`, from its PCI vendor and, for AMD, the memory
/// file its driver writes. None for what is not a known maker's card.
#[cfg(any(target_os = "linux", test))]
pub fn sysfs_card(vendor: &str, vram: Option<&str>) -> Option<Card> {
    let name = match vendor.trim() {
        "0x10de" => "NVIDIA graphics",
        "0x1002" => "AMD graphics",
        "0x8086" => "Intel graphics",
        _ => return None,
    };
    let memory = vram.and_then(|text| text.trim().parse::<u64>().ok());
    Some(Card::new(name, memory.filter(|bytes| *bytes > 0)))
}

#[cfg(target_os = "linux")]
fn read() -> Machine {
    let file = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
    let mut cards = nvidia_cards(&output_of("nvidia-smi", &NVIDIA_QUERY));
    let mut unsized_nvidia = false;
    let mut found: Vec<_> = std::fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_prefix("card"))
                .is_some_and(|number| {
                    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
                })
        })
        .collect();
    found.sort();
    let had_nvidia = !cards.is_empty();
    for path in found {
        let device = path.join("device");
        let vendor = std::fs::read_to_string(device.join("vendor")).unwrap_or_default();
        let vram = std::fs::read_to_string(device.join("mem_info_vram_total")).ok();
        let Some(card) = sysfs_card(&vendor, vram.as_deref()) else {
            continue;
        };
        if card.maker == Maker::Nvidia {
            // nvidia-smi named it already, with its memory, or is missing.
            unsized_nvidia |= !had_nvidia;
            if had_nvidia {
                continue;
            }
        }
        cards.push(card);
    }
    Machine {
        processor: cpuinfo_model(&file("/proc/cpuinfo")).unwrap_or_default(),
        apple: None,
        cards,
        memory: meminfo_total(&file("/proc/meminfo")).unwrap_or(0),
        unsized_nvidia,
    }
}

/// The chip in `sysctl -n machdep.cpu.brand_string`: "Apple M3 Pro". None
/// for an Intel Mac.
#[cfg(any(target_os = "macos", test))]
pub fn apple_chip(brand: &str) -> Option<AppleChip> {
    let rest = brand.trim().strip_prefix("Apple M")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let generation = digits.parse().ok()?;
    Some(AppleChip {
        generation,
        tier: rest[digits.len()..].trim().to_string(),
    })
}

/// A Mac from what `sysctl -n machdep.cpu.brand_string` and
/// `sysctl -n hw.memsize` printed.
#[cfg(any(target_os = "macos", test))]
pub fn mac(brand: &str, memsize: &str) -> Machine {
    Machine {
        processor: brand.trim().to_string(),
        apple: apple_chip(brand),
        cards: Vec::new(),
        memory: memsize.trim().parse().unwrap_or(0),
        unsized_nvidia: false,
    }
}

#[cfg(target_os = "macos")]
fn read() -> Machine {
    mac(
        &output_of("sysctl", &["-n", "machdep.cpu.brand_string"]),
        &output_of("sysctl", &["-n", "hw.memsize"]),
    )
}

/// Asked of PowerShell on Windows: the memory, the processor and the name
/// of each graphics card, one per line. A fixed line: nothing from outside
/// goes into it. (The cards' memory as Windows reports it stops at 4 GB, so
/// only nvidia-smi is believed about that.)
#[cfg(windows)]
const WINDOWS_QUERY: &str = "[string](Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory; (Get-CimInstance Win32_Processor | Select-Object -First 1).Name; (Get-CimInstance Win32_VideoController).Name";

/// A Windows computer from what [`WINDOWS_QUERY`] printed and what
/// `nvidia-smi` printed.
#[cfg(any(windows, test))]
pub fn windows(printed: &str, nvidia: &str) -> Machine {
    let mut lines = printed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let memory = lines.next().and_then(|line| line.parse().ok()).unwrap_or(0);
    let processor = lines.next().unwrap_or_default().to_string();
    let mut cards = nvidia_cards(nvidia);
    let mut unsized_nvidia = false;
    for name in lines {
        let card = Card::new(name, None);
        if card.maker == Maker::Nvidia {
            unsized_nvidia |= cards.is_empty();
            if !cards.is_empty() {
                continue;
            }
        }
        cards.push(card);
    }
    Machine {
        processor,
        apple: None,
        cards,
        memory,
        unsized_nvidia,
    }
}

#[cfg(windows)]
fn read() -> Machine {
    windows(
        &output_of(
            "powershell.exe",
            &["-NoProfile", "-NonInteractive", "-Command", WINDOWS_QUERY],
        ),
        &output_of("nvidia-smi.exe", &NVIDIA_QUERY),
    )
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn read() -> Machine {
    Machine {
        processor: String::new(),
        apple: None,
        cards: Vec::new(),
        memory: 0,
        unsized_nvidia: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`
    /// prints with two cards, and with a card that will not say.
    const NVIDIA: &str = "NVIDIA GeForce RTX 4090, 24564\nNVIDIA GeForce RTX 3060, 12288\n";
    const NVIDIA_ODD: &str = "NVIDIA RTX A2000 Laptop GPU, [N/A]\n\n";

    /// The start of `/proc/meminfo` and `/proc/cpuinfo` on the development
    /// laptop.
    const MEMINFO: &str =
        "MemTotal:       13496344 kB\nMemFree:         1048576 kB\nMemAvailable:    6291456 kB\n";
    const CPUINFO: &str = "processor\t: 0\nvendor_id\t: GenuineIntel\ncpu family\t: 6\nmodel\t\t: 186\nmodel name\t: 13th Gen Intel(R) Core(TM) i7-13700H\nstepping\t: 2\n";
    /// A Raspberry Pi's.
    const CPUINFO_ARM: &str = "processor\t: 0\nBogoMIPS\t: 108.00\n\nRevision\t: d04170\nModel\t\t: Raspberry Pi 5 Model B Rev 1.0\n";

    /// What PowerShell prints for `WINDOWS_QUERY` on a desktop with an
    /// NVIDIA card and on a laptop with Intel graphics alone.
    const WINDOWS_DESKTOP: &str = "68598104064\r\nAMD Ryzen 9 7950X 16-Core Processor            \r\nNVIDIA GeForce RTX 4090\r\nAMD Radeon(TM) Graphics\r\n";
    const WINDOWS_LAPTOP: &str =
        "17005666304\r\n12th Gen Intel(R) Core(TM) i5-1235U\r\nIntel(R) Iris(R) Xe Graphics\r\n";

    fn need(card_gb: u64, mac_gb: u64) -> Need {
        Need {
            bytes: 1,
            card_gb,
            mac_gb,
        }
    }

    fn laptop() -> Machine {
        Machine {
            processor: cpuinfo_model(CPUINFO).unwrap(),
            apple: None,
            cards: vec![sysfs_card("0x8086\n", None).unwrap()],
            memory: meminfo_total(MEMINFO).unwrap(),
            unsized_nvidia: false,
        }
    }

    #[test]
    fn nvidia_smi_names_each_card_with_its_memory() {
        let cards = nvidia_cards(NVIDIA);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].name, "NVIDIA GeForce RTX 4090");
        assert_eq!(cards[0].memory, Some(24_564 << 20));
        assert!(cards.iter().all(|card| card.maker == Maker::Nvidia));
        let odd = nvidia_cards(NVIDIA_ODD);
        assert_eq!(odd.len(), 1);
        assert_eq!(odd[0].memory, None);
        assert!(nvidia_cards("").is_empty());
        // With the unit left on, as without `nounits`.
        assert_eq!(
            nvidia_cards("Tesla T4, 15360 MiB")[0].memory,
            Some(15_360 << 20)
        );
    }

    #[test]
    fn linux_says_its_memory_processor_and_cards() {
        assert_eq!(meminfo_total(MEMINFO), Some(13_496_344 * 1024));
        assert_eq!(meminfo_total("MemFree: 1 kB"), None);
        assert_eq!(
            cpuinfo_model(CPUINFO).as_deref(),
            Some("13th Gen Intel(R) Core(TM) i7-13700H")
        );
        assert_eq!(
            cpuinfo_model(CPUINFO_ARM).as_deref(),
            Some("Raspberry Pi 5 Model B Rev 1.0")
        );
        let amd = sysfs_card("0x1002", Some("17163091968\n")).unwrap();
        assert_eq!((amd.maker, amd.memory), (Maker::Amd, Some(17_163_091_968)));
        assert_eq!(sysfs_card("0x8086", None).unwrap().maker, Maker::Intel);
        assert_eq!(sysfs_card("0x10de", None).unwrap().maker, Maker::Nvidia);
        assert_eq!(sysfs_card("0x1af4", None), None);
    }

    #[test]
    fn a_mac_is_known_by_its_chip() {
        let chip = |brand| apple_chip(brand).map(|chip| (chip.generation, chip.tier));
        assert_eq!(chip("Apple M3 Pro\n"), Some((3, "Pro".into())));
        assert_eq!(chip("Apple M1"), Some((1, String::new())));
        assert_eq!(chip("Apple M4 Max"), Some((4, "Max".into())));
        assert_eq!(chip("Apple M10 Ultra"), Some((10, "Ultra".into())));
        assert_eq!(chip("Intel(R) Core(TM) i9-9880H CPU @ 2.30GHz"), None);
        let m3 = mac("Apple M3 Max\n", "68719476736\n");
        assert_eq!(m3.memory, 64 * GIB);
        assert_eq!(m3.summary(), "Apple M3 Max, 64 GB of memory");
    }

    #[test]
    fn windows_says_it_through_one_fixed_line() {
        let desktop = windows(WINDOWS_DESKTOP, NVIDIA);
        assert_eq!(desktop.memory, 68_598_104_064);
        assert_eq!(desktop.processor, "AMD Ryzen 9 7950X 16-Core Processor");
        // The NVIDIA cards are nvidia-smi's, with their memory; the others
        // come from Windows.
        assert_eq!(desktop.cards.len(), 3);
        assert!(!desktop.unsized_nvidia);
        assert_eq!(desktop.cards[2].maker, Maker::Amd);
        let laptop = windows(WINDOWS_LAPTOP, "");
        assert_eq!(
            laptop.cards,
            [Card::new("Intel(R) Iris(R) Xe Graphics", None)]
        );
        let no_smi = windows(WINDOWS_DESKTOP, "");
        assert!(no_smi.unsized_nvidia);
        assert_eq!(windows("", ""), windows("\r\n", ""));
    }

    #[test]
    fn an_nvidia_card_with_enough_memory_fits() {
        let mut machine = laptop();
        machine.cards = nvidia_cards(NVIDIA);
        assert!(fits("X", &need(24, 36), &machine).yes());
        assert!(fits("X", &need(12, 36), &machine).yes());
        machine.cards.remove(0);
        assert!(!fits("X", &need(24, 36), &machine).yes());
        assert!(fits("X", &need(12, 36), &machine).yes());
        // Another maker's card of any size does not count.
        machine.cards = vec![Card::new("AMD Radeon RX 7900 XTX", Some(24 * GIB))];
        assert!(!fits("X", &need(12, 36), &machine).yes());
    }

    #[test]
    fn a_mac_fits_from_the_m3_with_enough_memory() {
        let m3 = mac("Apple M3 Pro", &(36 * GIB).to_string());
        assert!(fits("X", &need(24, 36), &m3).yes());
        assert!(!fits("X", &need(24, 48), &m3).yes());
        let m2 = mac("Apple M2 Ultra", &(192 * GIB).to_string());
        assert!(!fits("X", &need(24, 36), &m2).yes());
        let intel = mac(
            "Intel(R) Core(TM) i9-9880H CPU @ 2.30GHz",
            &(64 * GIB).to_string(),
        );
        assert!(!fits("X", &need(4, 8), &intel).yes());
    }

    #[test]
    fn this_laptop_fits_none_and_is_told_why() {
        let Fit::No(why) = fits("VibeVoice-ASR", &need(12, 18), &laptop()) else {
            panic!("an Intel laptop cannot run it");
        };
        assert_eq!(
            why,
            "VibeVoice-ASR needs an NVIDIA graphics card with 12 GB of memory or more, or a Mac with an M3 chip or newer and 18 GB of memory or more. This computer has 13th Gen Intel(R) Core(TM) i7-13700H, 13 GB of memory, Intel graphics."
        );
        let mut quiet = laptop();
        quiet.unsized_nvidia = true;
        let Fit::No(why) = fits("X", &need(4, 8), &quiet) else {
            panic!()
        };
        assert!(why.contains("nvidia-smi"), "{why}");
    }

    #[test]
    fn the_pictured_machine_fits_what_a_24_gb_card_holds() {
        let strong = Machine::pictured();
        assert!(fits("X", &need(24, 36), &strong).yes());
        assert!(strong.summary().contains("RTX 4090 with 24 GB"));
    }

    #[test]
    fn a_need_is_sound_only_with_room_to_spare() {
        let gb = |n: u64| n * GIB;
        // 10 GB of model: 11.5 with its room, which a 12 GB card holds and
        // a 16 GB Mac, at two thirds, does not.
        let ten = Need {
            bytes: gb(10),
            card_gb: 12,
            mac_gb: 18,
        };
        assert!(ten.is_sound());
        assert!(!Need { mac_gb: 16, ..ten }.is_sound());
        assert!(!Need { card_gb: 11, ..ten }.is_sound());
    }
}
