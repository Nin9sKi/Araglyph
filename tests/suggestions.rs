use araglyph::Engine;

#[test]
fn chat_and_full_menus() {
    let engine = Engine::connect().unwrap();
    for (raw, expected) in [
        ("yastaaaaaaaaaaaaaa", "ياسطىيييييي"),
        ("hahahahaha", "ههههههههههههههه"),
        ("HaHaHaHaHa!", "ههههههههههههههه!"),
        ("hhhhhhhh", "هههههههه"),
    ] {
        assert_eq!(engine.query(raw).unwrap()[0], expected);
    }
    assert!(
        engine
            .query("yastaaaaaaaaaaaaaa")
            .unwrap()
            .contains(&"ياسطى".to_string())
    );
    for token in [
        "almamlokah",
        "wokala2",
        "alsha5syah",
        "ma7soba",
        "almamlakah",
        "ezayak",
    ] {
        for n in [3, 5, 9] {
            let result = engine.query_with_context(token, None, n).unwrap();
            println!("{token} {n} {result:?}");
            assert_eq!(result.len(), n);
            assert_eq!(
                result
                    .iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                n
            );
        }
    }
}

#[test]
fn definite_article_vowels_and_long_arabic_words() {
    let engine = Engine::connect().unwrap();
    for (raw, want) in [
        ("alestina3y", "الاصطناعي"),
        ("elestina3y", "الاصطناعي"),
        ("alestena3y", "الاصطناعي"),
        ("al2estina3y", "الاصطناعي"),
        ("welestina3y", "والاصطناعي"),
        ("belestina3y", "بالاصطناعي"),
        ("alzakaa", "الذكاء"),
        ("alektesad", "الاقتصاد"),
        ("eleqtesad", "الاقتصاد"),
        ("alentekhabat", "الانتخابات"),
        ("alestekhdam", "الاستخدام"),
        ("alestethmar", "الاستثمار"),
        ("alemte7an", "الامتحان"),
        ("aleslam", "الإسلام"),
        ("alensan", "الإنسان"),
        ("alostaz", "الأستاذ"),
        ("alosra", "الأسرة"),
        ("alazma", "الأزمة"),
        ("alettifaq", "الاتفاق"),
        ("ale7tiram", "الاحترام"),
        ("elmo7adara", "المحاضرة"),
        ("elmowasafat", "المواصفات"),
        ("elmostawa", "المستوى"),
        ("elestefada", "الاستفادة"),
        ("elestefsar", "الاستفسار"),
        ("alestiqrar", "الاستقرار"),
        ("alestemrar", "الاستمرار"),
        ("alesteqbal", "الاستقبال"),
        ("alestegaba", "الاستجابة"),
        ("alestikshaf", "الاستكشاف"),
        ("alestirad", "الاستيراد"),
        ("alestihlak", "الاستهلاك"),
        ("aleste3dad", "الاستعداد"),
        ("alistiqlal", "الاستقلال"),
        ("el2e3lam", "الإعلام"),
        ("alekhtiyar", "الاختيار"),
        ("ale7teyagat", "الاحتياجات"),
        ("alamaken", "الأماكن"),
        ("al2awkat", "الأوقات"),
        ("al2adawat", "الأدوات"),
        ("al2asdeqa2", "الأصدقاء"),
    ] {
        let got = engine.query_with_context(raw, None, 5).unwrap();
        assert_eq!(got[0], want, "{raw}: {got:?}");
    }
}

#[test]
fn top_choice_independent_of_menu_length() {
    let engine = Engine::connect().unwrap();
    for (raw, wanted) in [
        ("almamlokah", "المملوكة"),
        ("almamlakah", "المملكة"),
        ("wokala2", "الوكلاء"),
        ("alsha5syah", "الشخصيه"),
        ("alsha5seya", "الشخصية"),
        ("el-mamlouka", "المملوكة"),
        ("ma7soba", "محسوبة"),
        ("alfatora", "الفاتورة"),
        ("alqa2ema", "القائمة"),
        ("mosaba2a", "مسابقة"),
        ("elmoshkla", "المشكلة"),
        ("alma7kama", "المحكمة"),
        ("ta3leemat", "تعليمات"),
        ("elsharika", "الشركة"),
        ("elmas2ola", "المسؤولة"),
        ("mabso6a", "مبسوطة"),
        ("ma7foza", "محفوظة"),
    ] {
        for size in [1, 3, 5, 9, 15] {
            let result = engine.query_with_context(raw, None, size).unwrap();
            assert_eq!(result[0], wanted, "{raw} at size {size}: {result:?}");
        }
    }
    let options = engine.query("wokala2").unwrap();
    assert!(options.contains(&"وكلاء".to_string()));
    assert!(!options.contains(&"وكلء".to_string()));
    assert_eq!(engine.query("alsha5syah").unwrap()[1], "الشخصية");
}

fn fold(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            'أ' | 'إ' | 'آ' => Some('ا'),
            'ى' => Some('ي'),
            'ة' => Some('ه'),
            ' ' | '\u{064b}'..='\u{065f}' | '\u{0670}' => None,
            other => Some(other),
        })
        .collect()
}

#[test]
fn ambiguity_resolved_by_previous_word() {
    let engine = Engine::connect().unwrap();
    for (previous, raw, want) in [
        ("ارفع", "3alam", "علم"),
        ("حول", "el3alam", "العالم"),
        ("طلب", "el3alam", "العلم"),
        ("محمد", "3ala", "علي"),
        ("تصبح", "3ala", "على"),
        ("مع", "men", "مين"),
        ("كيف", "el7al", "الحال"),
        ("هو", "el7al", "الحل"),
        ("رايح", "elgama3a", "الجامعة"),
    ] {
        assert_eq!(
            engine.query_with_context(raw, Some(previous), 5).unwrap()[0],
            want,
            "{previous} {raw}"
        );
    }
}

#[test]
fn egyptian_regression_set() {
    let (passed, total) = check_set(include_str!("egyptian.tsv"));
    assert!(passed >= 264 && total == 269);
}

#[test]
fn formal_regression_set() {
    let (passed, total) = check_set(include_str!("formal.tsv"));
    assert!(passed >= 97 && total == 100);
}

#[test]
fn mixed_regression_set() {
    let (passed, total) = check_set(include_str!("holdout.tsv"));
    assert!(passed >= 98 && total == 100);
}

#[test]
fn additional_word_set() {
    let (passed, total) = check_set(include_str!("unseen.tsv"));
    assert!(passed >= 81 && total == 100);
}

fn check_set(cases: &str) -> (usize, usize) {
    let engine = Engine::connect().unwrap();
    let mut total = 0;
    let mut passed = 0;
    for line in cases.lines() {
        let (raw, target) = line.split_once('\t').unwrap();
        let results = engine.query_with_context(raw, None, 5).unwrap();
        total += 1;
        if fold(&results[0]) == fold(target) {
            passed += 1;
        } else {
            println!("{raw} expected {target}, first {}", results[0]);
        }
    }
    println!("{passed}/{total} normalized first choices");
    (passed, total)
}
