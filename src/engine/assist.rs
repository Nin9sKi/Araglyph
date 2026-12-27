//! Optional local ranking rules shared by the typing service and settings preview.
use super::Engine;
use crate::{config, vocabulary};
use windows::core::Result;

#[derive(Default, Clone, Copy)]
struct Options {
    english: bool,
    context: bool,
    typos: bool,
    emoji: bool,
}

impl Engine {
    pub fn suggest(&self, token: &str, history: Option<&str>, limit: usize) -> Result<Vec<String>> {
        let features = Options {
            english: config::enabled("EnglishWords"),
            context: config::enabled("Sentence"),
            typos: config::enabled("Typos"),
            emoji: config::enabled("Emoji"),
        };
        let ranked = self.ranked(token, history.unwrap_or_default(), limit, features)?;
        let mut merged = vocabulary::personalize(token, ranked);
        merged.truncate(limit.clamp(1, 15));
        Ok(merged)
    }

    fn ranked(
        &self,
        token: &str,
        history: &str,
        limit: usize,
        options: Options,
    ) -> Result<Vec<String>> {
        let prev = if options.context {
            history.split_whitespace().next_back()
        } else {
            (!history.is_empty()).then_some(history)
        };
        let mut choices = self.query_with_context(token, prev, limit)?;
        if token.is_empty() || token.contains(char::is_whitespace) {
            return Ok(choices);
        }
        let key = token.to_ascii_lowercase();
        let exact = self.data.exact_ci.contains_key(&key);
        if options.typos
            && super::laughter(&key).is_none()
            && !key
                .as_bytes()
                .windows(4)
                .any(|w| w.iter().all(|&v| v == w[0]))
            && !exact
            && (5..=24).contains(&key.len())
            && key.bytes().any(|b| b.is_ascii_alphabetic())
            && !self.has_strong_morphological(&key)
        {
            // Use stable tie breaks even when the dictionary's hash seed changes.
            let best = self
                .data
                .exact_ci
                .iter()
                .filter(|(word, _)| one_edit(key.as_bytes(), word.as_bytes()))
                .flat_map(|(_, entries)| entries)
                .filter(|entry| entry.score >= 100)
                .max_by_key(|entry| (entry.score, &entry.arabic));
            if let Some(entry) = best {
                promote(&mut choices, &entry.arabic);
            }
        }
        if options.context
            && let Some(word) = continuation(history, &key)
        {
            promote(&mut choices, word);
        }
        if options.english && english(token, &key, exact) {
            promote(&mut choices, token);
        }
        if options.emoji
            && !choices.is_empty()
            && limit > 1
            && let Some(symbol) = emoji(&key)
        {
            choices.retain(|v| v != symbol);
            choices.insert(1, symbol.to_owned());
            // Keep the original spelling available instead of padding with nonwords.
            if choices.len() == 2 && limit > 2 && !choices.iter().any(|c| c == token) {
                choices.push(token.to_owned());
            }
        }
        choices.truncate(limit.clamp(1, 15));
        Ok(choices)
    }

    /// Returns true if the token cleanly splits into a known Arabic prefix + exact stem
    /// (e.g. `welketab`, `bel3arabi`, `felbeit`) so typo correction never replaces valid words.
    fn has_strong_morphological(&self, key: &str) -> bool {
        let mut found = false;
        self.collect_morphological(key, &mut |_, score| {
            if score >= 250 {
                found = true;
            }
        });
        found
    }
}

fn promote(choices: &mut Vec<String>, word: &str) {
    choices.retain(|v| v != word);
    choices.insert(0, word.to_owned());
}

fn one_edit(a: &[u8], b: &[u8]) -> bool {
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let i = short.iter().zip(long).take_while(|(x, y)| x == y).count();
    if short.len() < long.len() {
        return short[i..] == long[i + 1..];
    }
    i < short.len()
        && (short[i + 1..] == long[i + 1..]
            || (i + 1 < short.len()
                && short[i] == long[i + 1]
                && short[i + 1] == long[i]
                && short[i + 2..] == long[i + 2..]))
}

fn english(token: &str, lower: &str, exact: bool) -> bool {
    if !token.bytes().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    // Never hijack common Franco Arabic words or capitalized variants.
    if matches!(
        lower,
        "in" | "men"
            | "ana"
            | "isa"
            | "ya"
            | "fee"
            | "law"
            | "howa"
            | "min"
            | "eh"
            | "ma"
            | "me"
            | "la"
            | "noor"
            | "we"
            | "had"
            | "am"
            | "an"
            | "by"
            | "did"
            | "get"
            | "tab"
    ) {
        return false;
    }
    // Curated everyday English, work, tech, and brand vocabulary used in mixed Franco chat.
    // Free of everyday Egyptian/Arabic Franco collisions.
    const TERMS: &str = "\
the is are was were will would could should can have has do does \
this that these those there here it its you your he she they them us my our his her their \
and or but of on for to from at with about as if so then when where how what why who which \
yes no not now later today tomorrow yesterday tonight morning afternoon evening good night \
day week month year time hour hours minute minutes second seconds early late back soon \
please thanks thank sorry welcome hello hi hey bye goodbye okay ok fine great nice cool \
awesome amazing wonderful perfect excellent funny cute pretty beautiful sweet kind \
sure maybe probably actually basically literally honestly seriously definitely obviously \
finally already almost always never sometimes usually often again still also too either both \
each every everything everyone everybody nothing nobody someone somebody something anyone anything \
because since while during before after until unless though although however instead between \
through around under over above below inside outside behind near away together alone \
other another same different similar better worse best worst \
love like happy birthday friend friends family boss manager colleague client customer \
all any some more much very just really need want know think feel see look find let tell ask say \
go come take give try done wait make help call message send sent reply check open close \
read write new old next last first right left home work school office company business \
online offline busy free team group chat voice video photo picture image camera \
file files folder folders app apps phone mobile laptop computer keyboard screen mouse monitor \
game games gaming meeting meetings deadline schedule calendar event ticket flight hotel airport \
link links email mail inbox draft address number code copy paste cut undo redo save edit delete \
share join invite login logout account profile password settings system status error warning \
download downloads upload install uninstall setup update updates upgrade version release \
project projects report reports document design build push pull merge commit branch issue bug fix \
feature review feedback summary guide manual support contact privacy security license \
server client cloud drive sync backup restore snapshot history search filter export import \
website internet browser window desktop taskbar restart shutdown bluetooth hotspot network router \
stream podcast playlist channel post story reel reels comment follow subscribe mute block mention \
coffee tea water food lunch dinner breakfast pizza burger pasta chicken delivery order \
movie movies film series episode season music song album workout gym football match score \
monday tuesday wednesday thursday friday saturday sunday weekend holiday vacation \
january february march april may june july august september october november december \
windows macos linux android iphone ipad apple microsoft google gmail chrome firefox edge \
discord whatsapp instagram facebook youtube tiktok twitter reddit linkedin telegram github gitlab \
zoom teams slack notion spotify netflix amazon paypal visa araglyph \
pdf png jpg svg zip exe dll api sdk cli gui wifi usb vpn dns http https html css sql json \
lol brb btw asap idk omg tbh imo fyi afk";
    TERMS.split_ascii_whitespace().any(|term| term == lower)
        || (!exact && token.len() >= 3 && token.bytes().all(|c| c.is_ascii_uppercase()))
}

// Only complete an expression when both the recent Arabic words and the typed Franco variant match.
fn continuation(history: &str, token: &str) -> Option<&'static str> {
    let trimmed = history.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(hit) = match_continuation(trimmed, token) {
        return Some(hit);
    }
    // Check shorter trailing suffixes (last 2 words, then last 1 word for strong phrases).
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.len() >= 3 {
        let last2 = format!("{} {}", words[words.len() - 2], words[words.len() - 1]);
        if let Some(hit) = match_continuation(&last2, token) {
            return Some(hit);
        }
    }
    if words.len() >= 2 {
        let last1 = words[words.len() - 1];
        if let Some(hit) = match_continuation(last1, token) {
            return Some(hit);
        }
    }
    None
}

fn match_continuation(history: &str, token: &str) -> Option<&'static str> {
    let (variants, next) = match history {
        // Multi-word Egyptian & Arabic greetings / blessings
        "كل سنة" => ("wenta went enta wanta winta", "وأنت"),
        "كل سنة وأنت" | "كل سنة وانت" | "كل سنة وإنت" => {
            ("tayeb tayyeb tyeb tayb tayib", "طيب")
        }
        "كل سنة وأنتي" | "كل سنة وإنتي" | "كل سنة وانتي" => {
            ("tayeba tayyeba tayba", "طيبة")
        }
        "كل عام" => ("wentom wantom wento wentu", "وأنتم"),
        "كل عام وأنتم" => ("bkheir b5eir b5er bekheir", "بخير"),
        "عيد ميلاد" => ("sa3eed sa3id saeed sa3ed", "سعيد"),
        "إن شاء" | "ان شاء" | "ما شاء" | "الله ما شاء" | "سبحان" | "جزاك" | "بارك" | "بسم" => {
            ("allah alah ellah", "الله")
        }
        "بسم الله" => ("elra7man elrahman alrahman", "الرحمن"),
        "بسم الله الرحمن" => ("elra7eem elra7im elrahim alrahim", "الرحيم"),
        "السلام عليكم" => ("wra7met wara7met wra7ma wara7mat", "ورحمة"),
        "السلام عليكم ورحمة" => ("allah alah", "الله"),
        "عليكم ورحمة الله" => {
            ("wbarakato wabarakatoh wbarakatooh wabarakatu", "وبركاته")
        }
        "وعليكم السلام" => ("wra7met wara7met wara7mat", "ورحمة"),
        "الحمد لله" => ("3ala ala 3la", "على"),
        "الحمد لله على" => ("kol kul koll", "كل"),
        "لله على كل" => ("7al hal", "حال"),
        "جزاك الله" => ("kheir 5eir 5er khair khairan kheer", "خيرا"),
        "بارك الله" | "ربنا يبارك" | "الله يبارك" => {
            ("feek fik fek fyk", "فيك")
        }
        "أستغفر الله" => ("el3azeem el3azim al3azim", "العظيم"),
        "لا إله" => ("ela ella illa", "إلا"),
        "لا إله إلا" => ("allah alah", "الله"),
        "صباح الخير" | "مساء الخير" => ("ya yaa", "يا"),
        "أهلا" | "أهلاً" => ("wsahlan wasahlan wesahlan sahlan", "وسهلا"),
        "إنت عامل" | "أنت عامل" | "انت عامل" => ("eh eih eeh", "إيه"),
        "إنتي عاملة" | "انتي عاملة" => ("eh eih eeh", "إيه"),
        "مع ألف" => ("salama slama salamah", "سلامة"),
        "ألف" => ("mabrook mabrouk mabrok", "مبروك"),
        "تصبح على" => ("kheir 5er 5eir khair", "خير"),
        "هو ده" | "إنت عارف" | "انت عارف" => ("men meen min", "مين"),
        "على" => ("fekra fikra", "فكرة"),
        "لو" => ("sama7t samaht sm7t", "سمحت"),
        "من" => ("fadlak fadlek fdlak", "فضلك"),
        "بعد" => {
            return match token {
                "eznak" | "iznak" | "eznik" => Some("إذنك"),
                "keda" | "kda" | "kida" => Some("كده"),
                _ => None,
            };
        }
        "تحت" => ("amrak amrek 2amrak", "أمرك"),
        "ولا" => ("yehemak yhemak yehemek", "يهمك"),
        "مفيش" | "مافيش" => ("moshkela moshkla mushkila", "مشكلة"),
        "رمضان" => ("kareem karim krem", "كريم"),
        "عيد" => ("mobarak mubarak mobark", "مبارك"),
        "جمعة" => ("mobaraka mubaraka mobarka", "مباركة"),
        "إن شاء الله" => ("kheir 5eir 5er khair", "خير"),
        "قبل" | "عشان" | "علشان" => ("keda kda kida", "كده"),
        "مش" => ("3aref aref 3arf", "عارف"),
        _ => return None,
    };
    variants
        .split_ascii_whitespace()
        .any(|v| v == token)
        .then_some(next)
}

fn emoji(key: &str) -> Option<&'static str> {
    Some(match key {
        "7ob" | "hob" | "ba7ebak" | "ba7ebek" | "love" | "7abibi" | "7abibti" | "albi"
        | "2albi" => "❤️",
        "mabrook" | "mabrouk" | "mabrok" | "alfmabrook" | "birthday" | "party" => "🎉",
        "haha" | "hahaha" | "hahahaha" | "lol" | "hhhh" | "555" | "da7k" => "😂",
        "shokran" | "shukran" | "shkrn" | "thanks" | "merci" | "teslam" | "yarab" => "🙏",
        "inshallah" | "isa" | "el7amdolellah" | "mashallah" | "subhanallah" => "🤲",
        "tamam" | "tmam" | "ok" | "okay" | "eshta" | "mashi" | "mashy" | "gada3" => "👍",
        "ahlan" | "hello" | "hi" | "salam" | "mar7aba" | "bye" => "👋",
        "z3lan" | "za3lan" | "sad" | "asef" | "ma3lsh" | "m3lsh" | "sorry" => "😢",
        "far7an" | "far7ana" | "happy" | "smile" | "mabsot" | "mabsoot" => "😊",
        "nar" | "fire" | "gamed" | "gamda" | "ro3a" | "raw3a" => "🔥",
        "saba7" | "sabah" | "sbah" | "shams" | "morning" => "☀️",
        "tesba7" | "masaa" | "masa2" | "leil" | "night" | "ramadan" => "🌙",
        "ahwa" | "2ahwa" | "coffee" => "☕",
        "shai" | "shay" | "tea" => "🍵",
        "bravo" | "shater" | "shatra" | "3ash" => "👏",
        "ward" | "warda" | "fol" => "🌹",
        "negm" | "negma" | "star" | "2amar" | "qamar" => "⭐",
        "100" | "perfect" | "mazboot" => "💯",
        "khalas" | "5alas" | "done" => "✅",
        "estanna" | "stanna" | "wait" | "la7za" => "⏳",
        "pizza" => "🍕",
        "torta" | "cake" => "🎂",
        "hedeya" | "gift" => "🎁",
        "kora" | "koora" | "football" => "⚽",
        "sho8l" | "shoghl" | "work" => "💼",
        "beit" | "home" => "🏠",
        "3arabeya" | "car" => "🚗",
        "music" | "aghani" => "🎵",
        "film" | "movie" | "cinema" => "🎬",
        "ketab" | "book" => "📖",
        "matar" | "rain" => "🌧️",
        "ta3ban" | "tired" | "nam" | "nayem" => "😴",
        "bosa" | "boosa" => "😘",
        "wa7ashtni" | "wa7ashtini" => "🥺",
        "3asal" | "asal" => "🍯",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_existing_ranking() {
        let e = Engine::connect().unwrap();
        for word in ["ezayak", "meeting", "7ob", "mabrook", "ezyaak", "2026"] {
            assert_eq!(
                e.ranked(word, "يا", 5, Options::default()).unwrap(),
                e.query_with_context(word, Some("يا"), 5).unwrap()
            );
        }
    }

    #[test]
    fn mixed_language_emoji_typo_and_sentence() {
        let e = Engine::connect().unwrap();
        let o = Options {
            english: true,
            context: true,
            typos: true,
            emoji: true,
        };
        let top = |word, history| e.ranked(word, history, 5, o).unwrap().remove(0);
        // Smart English preserves real English words & non-lexicon ALL-CAPS acronyms
        assert_eq!(top("Meeting", ""), "Meeting");
        assert_eq!(top("download", ""), "download");
        assert_eq!(top("API", ""), "API");
        // Never hijacks everyday Franco Arabic words
        assert_ne!(top("ANA", ""), "ANA");
        assert_eq!(top("we", ""), "و");
        assert_eq!(top("had", ""), "حد");
        // Sentence-aware suggestions
        assert_eq!(top("men", "إنت عارف"), "مين");
        assert_eq!(top("wenta", "كل سنة"), "وأنت");
        assert_eq!(top("7al", "لله على كل"), "حال");
        assert_eq!(top("kheir", "إن شاء الله"), "خير");
        assert_eq!(top("kareem", "رمضان"), "كريم");
        // Automatic typo correction without breaking valid morphological words
        assert_eq!(top("ezyaak", ""), "إزيك");
        assert_eq!(top("welketab", ""), "والكتاب");
        // Emoji suggestion placed at index 1 without replacing #1 Arabic choice
        let choices = e.ranked("mabrook", "", 3, o).unwrap();
        assert_eq!(choices[0], "مبروك");
        assert_eq!(choices[1], "🎉");
        assert_eq!(choices.len(), 3);
    }

    #[test]
    fn bounded_typo_matching() {
        for other in ["ezyaak", "ezayk", "ezayakk", "ezayakx", "ezayek"] {
            assert!(one_edit(b"ezayak", other.as_bytes()));
        }
        assert!(!one_edit(b"ezayak", b"ezaay"));
        assert!(!one_edit(b"ezayak", b"ezayak"));
    }
}
