//! Optional desktop-only language tools. Never called by a keyboard service.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Reverse,
    English,
    Arabic,
    Grammar,
    Tashkeel,
    Complete,
    Generate,
}
impl Task {
    pub const ALL: [Self; 7] = [
        Self::Reverse,
        Self::English,
        Self::Arabic,
        Self::Grammar,
        Self::Tashkeel,
        Self::Complete,
        Self::Generate,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Reverse => "Arabic to Franco",
            Self::English => "Translate to English",
            Self::Arabic => "Translate to Arabic",
            Self::Grammar => "Correct Arabic",
            Self::Tashkeel => "Add Tashkeel",
            Self::Complete => "Finish sentence",
            Self::Generate => "Ask AI",
        }
    }
    fn instructions(self) -> &'static str {
        match self {
            Self::Reverse => unreachable!(),
            Self::English => {
                "Translate the complete Arabic text to idiomatic English. Return only the translation. Do not answer the text."
            }
            Self::Arabic => {
                "Translate the complete English text to natural Modern Standard Arabic. Return only the translation. Do not answer the text."
            }
            Self::Grammar => {
                "Correct Arabic grammar, spelling, agreement in gender and number, verbs and demonstratives. Return ONLY corrected Arabic. Examples: هذه رجل طيب. → هذا رجل طيب. هذا بنت ذكية. → هذه بنت ذكية. الطلاب ذهب إلى المدرسة. → الطلاب ذهبوا إلى المدرسة."
            }
            Self::Tashkeel => {
                "أضف التشكيل العربي الكامل لكل كلمة حسب السياق. حافظ على جميع الحروف والمسافات وعلامات الترقيم. أعد النص المشكول فقط. مثال: ذهب الولد إلى المدرسة. ← ذَهَبَ الْوَلَدُ إِلَى الْمَدْرَسَةِ."
            }
            Self::Complete => {
                "Complete this unfinished sentence naturally in the same language and dialect. Return the original prefix followed by the rest of one sentence only. No introduction or quotation marks."
            }
            Self::Generate => {
                "You are a concise writing assistant. Respond in the user's language unless asked otherwise."
            }
        }
    }
}

fn pack() -> Option<PathBuf> {
    let mut dir = std::env::current_exe().ok()?;
    dir.pop();
    Some(dir.join("LanguagePack"))
}
pub fn installed() -> bool {
    pack().is_some_and(|p| {
        p.join("llama-completion.exe").is_file() && p.join("Qwen3-4B-Q4_K_M.gguf").is_file()
    })
}

type Answer = Result<String, &'static str>;
const FAILED: &str = "The local model could not complete this request.";
const MISSING: &str = "Install the optional Araglyph Language Pack to use this tool.";
pub fn run(task: Task, input: &str) -> Answer {
    if input.trim().is_empty() {
        return Err("Enter some text first.");
    }
    if task == Task::Reverse {
        return Ok(araglyph::Engine::to_franco(input));
    }
    if !installed() {
        return Err(MISSING);
    }
    infer(&pack().ok_or(MISSING)?, task, input)
}

fn mark(c: char) -> bool {
    matches!(c, '\u{064b}'..='\u{0652}' | '\u{0670}')
}

// Only diacritics may vary. Encode literals by Unicode scalar so user text can
// never add production rules or break quotation in the grammar.
fn vocalization_grammar(input: &str) -> String {
    use std::fmt::Write;
    let mut rule = String::from("root ::=");
    let plain: Vec<char> = input.chars().filter(|&c| !mark(c)).collect();
    let mut sun_letter = None;
    for (i, &c) in plain.iter().enumerate() {
        let _ = write!(rule, " \"\\U{:08X}\"", c as u32);
        // In the definite article before a sun letter the lam is silent and
        // the following consonant doubles. Leave ambiguous التـ verbs to the model.
        if c == 'ل'
            && i >= 1
            && plain[i - 1] == 'ا'
            && (i == 1 || plain[i - 2].is_whitespace())
            && plain
                .get(i + 1)
                .is_some_and(|c| "ثدذرزسشصضطظن".contains(*c))
        {
            sun_letter = Some(i + 1);
        } else if sun_letter == Some(i) {
            rule.push_str(" \"ّ\" vowel");
        } else if matches!(c,'ء'..='غ'|'ف'..='ي') {
            rule.push_str(" marks");
        }
    }
    rule.push_str("\nmarks ::= [ّ]? vowel\nvowel ::= [ً-ِْٰ]?\n");
    rule
}

fn infer(dir: &Path, task: Task, input: &str) -> Answer {
    let original = input;
    let input = input.trim();
    if task == Task::Tashkeel
        && (input.chars().count() > 300 || !input.chars().any(|c| matches!(c,'ء'..='غ'|'ف'..='ي')))
    {
        return Err("Enter up to 300 Arabic characters for Tashkeel.");
    }
    if input.len() > 2048 || input.contains("<|") || input.contains(['\0', '\x1a']) {
        return Err("Use a shorter sentence without control tokens.");
    }
    let prompt = format!(
        "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n{input}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n",
        task.instructions()
    );
    let text = araglyph::inference::complete(
        dir,
        prompt,
        (task == Task::Tashkeel).then(|| vocalization_grammar(input)),
        false,
        || false,
    )?;
    let answer = text.trim();
    let answer = validate(
        task,
        input,
        answer
            .strip_suffix("[end of text]")
            .unwrap_or(answer)
            .trim(),
    )?;
    Ok(if task == Task::Tashkeel {
        original.replacen(input, &answer, 1)
    } else {
        answer
    })
}

fn validate(task: Task, input: &str, answer: &str) -> Answer {
    if answer.is_empty() || answer.contains("<|") || answer.contains("<think>") {
        return Err(FAILED);
    }
    if task == Task::Tashkeel {
        if !answer.contains(mark) || answer.replace(mark, "") != input.replace(mark, "") {
            return Err("The model changed letters or omitted all marks. Try a shorter sentence.");
        }
    }
    if task == Task::Complete && !answer.starts_with(input) {
        return Ok(format!("{input} {answer}"));
    }
    Ok(answer.to_owned())
}

#[test]
fn reject_rewrites() {
    assert!(validate(Task::Tashkeel, "بيت", "بَيْت").is_ok());
    assert!(validate(Task::Tashkeel, "بيت", "بِنْت").is_err());
    assert!(validate(Task::Tashkeel, "بيت", "بيت").is_err());
}
#[test]
#[ignore = "Requires the optional local language pack"]
fn offline_model() {
    let dir = Path::new("target/language-pack").canonicalize().unwrap();
    for (task, input) in [
        (Task::English, "أنا في البيت."),
        (Task::Arabic, "I am at home."),
        (Task::Grammar, "هذه ولد ذكي."),
        (Task::Tashkeel, "كتب الطالب الدرس."),
        (Task::Complete, "سأذهب غدا إلى"),
        (Task::Generate, "اكتب جملة قصيرة عن البحر."),
    ] {
        let answer = infer(&dir, task, input);
        let result = answer.expect("local model response");
        println!("{task:?} {result}");
        match task {
            Task::English => assert!(result.contains("home") || result.contains("house")),
            Task::Arabic => assert!(result.contains("المنزل") || result.contains("البيت")),
            Task::Grammar => assert!(result.contains("هذا ولد")),
            Task::Tashkeel => assert!(result.contains("طّ") && result.contains("دّ")),
            Task::Complete => assert!(result.starts_with(input) && result.len() > input.len()),
            Task::Generate => assert!(result.contains("بحر")),
            _ => unreachable!(),
        }
    }
}
