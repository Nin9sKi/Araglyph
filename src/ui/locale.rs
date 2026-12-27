use gpui::SharedString;
use std::sync::atomic::{AtomicBool, Ordering};

static ARABIC: AtomicBool = AtomicBool::new(false);
pub fn set_arabic(value: bool) {
    ARABIC.store(value, Ordering::Relaxed);
}
pub fn arabic() -> bool {
    ARABIC.load(Ordering::Relaxed)
}
pub fn tr(s: &'static str) -> &'static str {
    translation(s).unwrap_or(s)
}
pub fn local(s: SharedString) -> SharedString {
    translation(&s).map(SharedString::from).unwrap_or(s)
}
fn translation(s: &str) -> Option<&'static str> {
    if !arabic() {
        return None;
    }
    Some(match s {
        "General" => "عام",
        "Interface language" => "لغة الواجهة",
        "AI suggestions" => "اقتراحات الذكاء الاصطناعي",
        "Review word choices locally after a pause. Keep typing to cancel." => {
            "يراجع النموذج المحلي الاقتراحات عند التوقف قليلًا. واصل الكتابة لإلغاء المراجعة."
        }
        "Requires the optional Language Pack. Regular suggestions still work." => {
            "تحتاج إلى حزمة اللغة الاختيارية. تستمر الاقتراحات العادية في العمل."
        }
        "Typing" => "الكتابة",
        "Vocabulary" => "المفردات",
        "Shortcuts" => "الاختصارات",
        "Indicator" => "المؤشر",
        "Diagnostics" => "التشخيص",
        "Language tools" => "أدوات اللغة",
        "Profile activation, system integration, appearance, and portable backups." => {
            "تفعيل لوحة المفاتيح والتكامل مع النظام والمظهر والنسخ الاحتياطي."
        }
        "Arabic candidate suggestions, smart URL protection, and learning behavior." => {
            "اقتراحات الكلمات العربية وحماية الروابط والتعلّم."
        }
        "Custom Franco-to-Arabic dictionary entries (one Franco = Arabic pair per line)." => {
            "أضف الكلمات بصيغة فرانكو = عربي، كلمة واحدة في كل سطر."
        }
        "Global app shortcuts and in-composition keys. Windows handles Alt + Shift natively." => {
            "اختصارات التطبيق والكتابة. يتحكم ويندوز في اختصار Alt + Shift."
        }
        "Always-accessible floating language badge. Drag to move, click to switch." => {
            "اسحب مؤشر اللغة لتحريكه أو انقر عليه لتغيير اللغة."
        }
        "Standalone Rust engine status, Windows TSF & COM health, and repair." => {
            "حالة المحرك وخدمات الإدخال في ويندوز وإصلاح الأعطال."
        }
        "Convert Arabic to Franco, translate, edit or complete a sentence offline." => {
            "حوّل النص إلى فرانكو أو ترجمه أو صححه أو أكمله دون اتصال بالإنترنت."
        }
        "One language. Two scripts." => "لغة واحدة بطريقتين للكتابة.",
        "Use Arabic in Settings" => "استخدام اللغة العربية في الإعدادات",
        "WINDOWS INPUT & SYSTEM" => "إعدادات الإدخال والنظام",
        "Araglyph in Arabic (Egypt)" => "أراغليف ضمن العربية (مصر)",
        "Register Araglyph in the Windows language switcher under Arabic (Egypt)" => {
            "إظهار أراغليف في قائمة لوحات المفاتيح ضمن العربية (مصر)"
        }
        "Profile not registered yet — install Araglyph or check Diagnostics" => {
            "لم تُسجّل اللوحة بعد. ثبّت أراغليف أو افتح التشخيص."
        }
        "Preferred Arabic profile" => "لوحة المفاتيح العربية المفضلة",
        "Araglyph is currently the default keyboard when switching to Arabic (Egypt)" => {
            "أراغليف هو لوحة المفاتيح الافتراضية للعربية (مصر)"
        }
        "Make Araglyph the default profile for Arabic (Egypt) while keeping Arabic 101" => {
            "اجعل أراغليف اللوحة الافتراضية مع الاحتفاظ بلوحة العربية ١٠١"
        }
        "Start with Windows" => "بدء التشغيل مع ويندوز",
        "Launch silently in the system tray when you sign in" => {
            "تشغيل التطبيق في منطقة الإعلام عند تسجيل الدخول"
        }
        "Close to system tray" => "تصغير إلى منطقة الإعلام عند الإغلاق",
        "Keep global shortcuts and the floating indicator running when closing this window" => {
            "استمرار عمل الاختصارات والمؤشر العائم عند إغلاق النافذة"
        }
        "APPEARANCE & MATERIAL" => "المظهر والخلفية",
        "Theme" => "المظهر",
        "Follow Windows 11 automatically or choose Light / Dark" => {
            "اتبع إعدادات ويندوز أو اختر المظهر الفاتح أو الداكن"
        }
        "System" => "النظام",
        "Light" => "فاتح",
        "Dark" => "داكن",
        "Windows 11 Mica backdrop" => "خلفية ميكا في ويندوز ١١",
        "Subtle translucent desktop material behind the sidebar and window" => {
            "خلفية شبه شفافة للشريط الجانبي والنافذة"
        }
        "PORTABLE BACKUP" => "النسخ الاحتياطي",
        "Export portable backup" => "تصدير نسخة احتياطية",
        "Save preferences, feature toggles, shortcuts and vocabulary to an .araglyph file" => {
            "حفظ التفضيلات والميزات والاختصارات والمفردات في ملف ‎.araglyph"
        }
        "Restore preferences and words" => "استعادة التفضيلات والكلمات",
        "Atomically restore from an .araglyph or legacy .7arf backup file with full validation" => {
            "استعادة نسخة ‎.araglyph أو ‎.7arf بعد التحقق منها"
        }
        "ABOUT & LICENSE" => "عن التطبيق والترخيص",
        "Use Araglyph" => "استخدم أراغليف",
        "Save..." => "حفظ…",
        "Open..." => "فتح…",
        "CANDIDATE POPUP" => "قائمة الاقتراحات",
        "Candidate suggestions" => "اقتراحات الكلمات",
        "Show a focus-preserving Arabic suggestion menu while typing Franco" => {
            "إظهار الاقتراحات العربية أثناء الكتابة بالفرانكو"
        }
        "Suggestion count" => "عدد الاقتراحات",
        "Total choices available before the original spelling" => {
            "عدد الخيارات قبل عرض الكلمة الأصلية"
        }
        "Arabic font size" => "حجم الخط العربي",
        "Size of Arabic candidate text in the popup menu (14 – 36 px)" => {
            "حجم خط الاقتراحات من ١٤ إلى ٣٦ بكسل"
        }
        "Candidate shortcuts" => "اختصارات اختيار الكلمات",
        "Keys used to pick a numbered candidate directly from the popup" => {
            "مفاتيح اختيار الاقتراحات المرقّمة"
        }
        "OPTIONAL TYPING FEATURES" => "ميزات الكتابة الاختيارية",
        "Smart English detection" => "التعرّف الذكي على الإنجليزية",
        "Sentence-aware suggestions" => "اقتراحات حسب سياق الجملة",
        "Automatic typo correction" => "التصحيح التلقائي لأخطاء الكتابة",
        "Emoji suggestions" => "اقتراح الرموز التعبيرية",
        "Compact horizontal menu" => "قائمة أفقية مصغّرة",
        "Per-app preferences" => "تفضيلات لكل تطبيق",
        "Personal shortcuts" => "اختصارات شخصية",
        "Automatic local backup" => "النسخ الاحتياطي المحلي التلقائي",
        "Keep common English words like meeting and download naturally. Arabic stays available below." => {
            "احتفظ بالكلمات الإنجليزية الشائعة واعرض الخيارات العربية أسفلها."
        }
        "Improve candidate ranking using up to three preceding Arabic words in the active field." => {
            "استخدم حتى ثلاث كلمات سابقة لترتيب الاقتراحات."
        }
        "Recognize common Franco typing mistakes while keeping valid dictionary words untouched." => {
            "صحّح أخطاء الفرانكو الشائعة مع الحفاظ على الكلمات الصحيحة."
        }
        "Offer contextually relevant emoji choices alongside Arabic words like mabrook and 7ob." => {
            "اعرض رموزًا مناسبة بجوار كلمات مثل مبروك وحب."
        }
        "Show up to three suggestions side by side. Use Left/Right or Up/Down to move between choices." => {
            "اعرض حتى ثلاثة اقتراحات متجاورة وتنقّل بينها بالأسهم."
        }
        "With Araglyph active, press Ctrl + Alt + F10 to pause or resume it for the current application." => {
            "اضغط Ctrl + Alt + F10 لإيقاف التحويل أو استئنافه في التطبيق الحالي."
        }
        "Saved per-app pauses (click an app to resume)" => {
            "التطبيقات المتوقفة مؤقتًا (انقر للاستئناف)"
        }
        "Resume all" => "استئناف الكل",
        "SMART PROTECTION & PERSONALIZATION" => "الحماية والتخصيص",
        "Arabic punctuation" => "علامات الترقيم العربية",
        "Convert ?, , and ; to Arabic ؟ ، ؛ while typing Arabic (keeps English punctuation for Latin words)" => {
            "تحويل علامات الترقيم تلقائيًا إلى ؟ ، ؛ أثناء الكتابة بالعربية فقط"
        }
        "Protect addresses and paths" => "حماية العناوين والمسارات",
        "Keep URLs (http:, www.), email addresses (@), and file paths (\\) in Latin" => {
            "الاحتفاظ بالروابط والبريد الإلكتروني ومسارات الملفات بالحروف اللاتينية"
        }
        "Personal vocabulary" => "المفردات الشخصية",
        "Prioritize your custom dictionary and learned choices above default candidates" => {
            "إعطاء الأولوية لقاموسك واختياراتك المحفوظة"
        }
        "Learn explicit selections" => "تعلّم اختياراتي",
        "Remember candidates you pick via shortcut or click (off by default, local only)" => {
            "حفظ الكلمات التي تختارها بالنقر أو بالاختصار على جهازك فقط"
        }
        "Clear learned choices" => "مسح الاختيارات المحفوظة",
        "Reset..." => "مسح…",
        "Reset Learned" => "مسح التعلّم",
        "Import" => "استيراد",
        "Export" => "تصدير",
        "Save Changes" => "حفظ التغييرات",
        "Restore previous" => "استعادة السابق",
        "Add" => "إضافة",
        "Reset" => "إعادة ضبط",
        "VOCABULARY AND SHORTCUTS   ·   7abibi = حبيبي   ·   /brb = راجع حالاً" => {
            "المفردات والاختصارات   ·   7abibi = حبيبي   ·   /brb = راجع حالاً"
        }
        "GLOBAL APP SHORTCUTS (WHILE ARAGLYPH RUNS)" => "اختصارات عامة أثناء تشغيل التطبيق",
        "IN-COMPOSITION TYPING SHORTCUTS" => "اختصارات أثناء الكتابة",
        "Switch English and Araglyph" => "التبديل بين الإنجليزية وأراغليف",
        "Toggle active foreground keyboard between English and Araglyph" => {
            "تغيير لوحة المفاتيح في النافذة الحالية"
        }
        "Enable or disable Araglyph" => "تفعيل أراغليف أو تعطيله",
        "Add or remove Araglyph from the Arabic (Egypt) input switcher" => {
            "إظهار أراغليف أو إخفاؤه ضمن العربية (مصر)"
        }
        "Show or hide floating indicator" => "إظهار المؤشر العائم أو إخفاؤه",
        "Toggle visibility of the floating language badge" => "تغيير حالة ظهور مؤشر اللغة",
        "Open Araglyph settings" => "فتح إعدادات أراغليف",
        "Bring the Araglyph window to the foreground from anywhere" => {
            "إظهار نافذة أراغليف من أي تطبيق"
        }
        "English bypass for one word" => "كتابة كلمة واحدة بالإنجليزية",
        "Keep the current word in Latin letters until Space or Enter" => {
            "الاحتفاظ بالحروف اللاتينية حتى تضغط مسافة أو إدخال"
        }
        "Undo last conversion" => "التراجع عن آخر تحويل",
        "Restore the original Franco text at the current caret" => {
            "استعادة النص الأصلي بالفرانكو عند المؤشر"
        }
        "Rebind" => "تغيير",
        "Cancel" => "إلغاء",
        "BEHAVIOR" => "السلوك",
        "Show floating indicator" => "إظهار مؤشر اللغة",
        "Display a focus-preserving language pill showing ENG / ARAG / ARA" => {
            "إظهار اللغة الحالية عبر مؤشر ENG / ARAG / ARA"
        }
        "Always on top" => "دائمًا في المقدمة",
        "Keep the floating pill visible above other desktop windows" => {
            "عرض المؤشر فوق النوافذ الأخرى"
        }
        "Hide during inactivity" => "الإخفاء عند الخمول",
        "Automatically fade out after 8 seconds with no keyboard or mouse input" => {
            "إخفاء المؤشر بعد ٨ ثوانٍ دون استخدام الفأرة أو لوحة المفاتيح"
        }
        "SIZE, OPACITY & POSITION" => "الحجم والشفافية والموقع",
        "Scale" => "الحجم",
        "Adjust floating badge size from 75% to 175%" => "ضبط حجم المؤشر بين ٧٥٪ و١٧٥٪",
        "Opacity" => "العتامة",
        "Adjust badge translucency from 40% to 100%" => "ضبط عتامة المؤشر بين ٤٠٪ و١٠٠٪",
        "Reset position" => "إعادة ضبط الموقع",
        "COMPONENT HEALTH" => "حالة المكونات",
        "DETAILED REPORT" => "التقرير المفصّل",
        "Check for updates" => "التحقق من التحديثات",
        "Open Releases" => "الإصدارات",
        "Copy Report" => "نسخ التقرير",
        "Refresh" => "تحديث",
        "Repair Araglyph" => "إصلاح أراغليف",
        "Install updates automatically" => "تثبيت التحديثات تلقائيًا",
        "When you check for updates, install verified immutable releases after Windows approval. Save vocabulary changes first." => {
            "عند التحقق، ثبّت الإصدار الموثّق غير القابل للتعديل بعد موافقة ويندوز. احفظ مفرداتك أولًا."
        }
        "Arabic to Franco" => "من العربية إلى فرانكو",
        "Translate to English" => "ترجمة للإنجليزية",
        "Translate to Arabic" => "ترجمة للعربية",
        "Correct Arabic" => "تصحيح العربية",
        "Add Tashkeel" => "تشكيل النص",
        "Finish sentence" => "إكمال الجملة",
        "Ask AI" => "اسأل الذكاء الاصطناعي",
        "Offline AI ready" => "النموذج المحلي جاهز",
        "Arabic to Franco is ready" => "التحويل إلى فرانكو جاهز",
        "For translation, grammar and writing, install the separate Araglyph Language Pack (2.5 GB)." => {
            "ثبّت حزمة اللغة المنفصلة (٢٫٥ جيجابايت) للترجمة والتصحيح والكتابة."
        }
        "Show Tashkeel option" => "إظهار خيار التشكيل",
        "Adds a button for vowel marks here only. Normal typing stays unchanged." => {
            "يضيف زرًا لتشكيل النص هنا فقط دون تغيير الكتابة العادية."
        }
        "Enter up to 300 Arabic characters for Tashkeel." => {
            "أدخل نصًا عربيًا لا يزيد عن ٣٠٠ حرف للتشكيل."
        }
        "Type or paste a sentence here…" => "اكتب جملة هنا أو الصقها…",
        "Working offline…" => "جارٍ المعالجة محليًا…",
        "Result" => "النتيجة",
        "Copy result" => "نسخ النتيجة",
        "Only text entered here is processed. Review AI suggestions before using them." => {
            "تقتصر المعالجة على النص المدخل هنا. راجع اقتراحات النموذج قبل استخدامها."
        }
        "The local model could not complete this request." => "تعذّرت معالجة الطلب بالنموذج المحلي.",
        "Enter some text first." => "أدخل نصًا أولًا.",
        "Use a shorter sentence without control tokens." => "استخدم جملة أقصر دون رموز تحكّم.",
        "The model changed letters or omitted all marks. Try a shorter sentence." => {
            "غيّر النموذج بعض الحروف أو لم يضف تشكيلًا. جرّب جملة أقصر."
        }
        "In Vocabulary, save /brb = راجع حالاً then type brb followed by Space to expand it." => {
            "احفظ ‎/brb = راجع حالاً في المفردات ثم اكتب brb واضغط مسافة."
        }
        "Keep an automatic local recovery copy of preferences and vocabulary before changes." => {
            "حفظ نسخة محلية من التفضيلات والمفردات قبل التعديل."
        }
        "Initializing built-in Rust engine..." => "جارٍ تشغيل المحرك…",
        "Loading standalone offline Arabic lexicon and context model." => {
            "جارٍ تحميل القاموس ونموذج السياق…"
        }
        "Standalone offline engine ready" => "المحرك المحلي جاهز",
        "Built-in Rust Arabizi engine active · 100% offline · zero external dependencies." => {
            "محرك الفرانكو يعمل بالكامل دون اتصال بالإنترنت."
        }
        "Built-in engine active." => "المحرك يعمل.",
        "Engine check needs attention" => "تحقق من المحرك",
        "Looking up candidates..." => "جارٍ البحث عن اقتراحات…",
        "Type a Franco word above to preview offline Arabic candidates immediately." => {
            "اكتب كلمة بالفرانكو لمعاينة الاقتراحات."
        }
        "Profile Unavailable" => "اللوحة غير متاحة",
        "Try typing Franco (e.g. ezayak, 7abibi, shokran)..." => {
            "جرّب كتابة ezayak أو 7abibi أو shokran…"
        }
        "Franco or /shortcut" => "فرانكو أو اختصار",
        "Word or phrase" => "كلمة أو عبارة",
        "Manually check GitHub Releases for a newer version. Typing stays 100% offline with zero background requests." => {
            "تحقق من إصدار أحدث على GitHub. لا يحتاج محرك الكتابة إلى الإنترنت."
        }
        "Checking GitHub Releases manually..." => "جارٍ البحث عن تحديثات…",
        "Check failed" => "تعذّر التحقق",
        "Up to date" => "أحدث إصدار",
        "Update available" => "يتوفر تحديث",
        "No release yet" => "لا يوجد إصدار منشور",
        "Checking..." => "جارٍ التحقق…",
        "Read-Only Local Checks" => "فحوص محلية للقراءة فقط",
        "Standalone Rust Engine" => "المحرك المحلي",
        "64-bit TSF DLL" => "خدمة الكتابة ٦٤ بت",
        "32-bit TSF DLL" => "خدمة الكتابة ٣٢ بت",
        "Arabic (Egypt) TSF Profile" => "لوحة العربية (مصر)",
        "Ready" => "جاهز",
        "Enabled" => "مفعّل",
        "Disabled" => "معطّل",
        "Missing" => "غير موجود",
        "Engine ready" => "المحرك جاهز",
        "Offline" => "دون اتصال",
        "Restore" => "استعادة",
        "Import Vocabulary" => "استيراد المفردات",
        "Restore Backup" => "استعادة النسخة الاحتياطية",
        "Restore local backup?" => "هل تريد استعادة النسخة المحلية؟",
        "Clear Learned Choices" => "مسح الاختيارات المحفوظة",
        "Restore Complete" => "اكتملت الاستعادة",
        "Repair & Verify Araglyph" => "إصلاح أراغليف والتحقق منه",
        "Repair Now" => "إصلاح الآن",
        "Run Probes" => "تشغيل الفحوص",
        "Vocabulary Saved" => "تم حفظ المفردات",
        "Repair Failed" => "تعذّر الإصلاح",
        "Save" => "حفظ",
        "Clear" => "مسح",
        "Import Failed" => "تعذّر الاستيراد",
        "Export Failed" => "تعذّر التصدير",
        "Reset Complete" => "تمت إعادة الضبط",
        "Restore Failed" => "تعذّرت الاستعادة",
        "Click Rebind and press any letter A–Z (or Esc to cancel). Press Ctrl + Alt + F10 in any app to pause/resume per-app typing. Windows handles Alt + Shift and Win + Space natively." => {
            "انقر على تغيير ثم اضغط على حرف إنجليزي أو Esc للإلغاء. استخدم Ctrl + Alt + F10 لإيقاف الكتابة في تطبيق أو استئنافها."
        }
        "Enable Automatic local backup on the Typing page to keep a recovery copy before changes." => {
            "فعّل النسخ الاحتياطي المحلي في صفحة الكتابة لحفظ نسخة قبل التعديل."
        }
        "Stored privately in %LOCALAPPDATA%\\Araglyph\\vocabulary.tsv · Press Ctrl + S to save." => {
            "يتم الحفظ على جهازك فقط. اضغط Ctrl + S للحفظ."
        }
        "Verified installer started." => "بدأ تشغيل برنامج التثبيت بعد التحقق منه.",
        "Native Franco Arabic transliteration for Windows. One language. Two scripts." => {
            "حوّل الفرانكو إلى حروف عربية في ويندوز. لغة واحدة بطريقتين للكتابة."
        }
        "Enter both a Franco word and its Arabic text." => "أدخل كلمة بالفرانكو وكتابتها بالعربية.",
        "Shortcut Unavailable" => "الاختصار غير متاح",
        "Incomplete Entry" => "بيانات غير مكتملة",
        "Invalid Entry" => "بيانات غير صالحة",
        "Duplicate Shortcut" => "اختصار مكرر",
        "Shortcut Error" => "خطأ في الاختصار",
        "Shortcut Saved" => "تم حفظ الاختصار",
        "Vocabulary Format Error" => "خطأ في تنسيق المفردات",
        "Could Not Save Vocabulary" => "تعذّر حفظ المفردات",
        "Vocabulary exported" => "تم تصدير المفردات",
        "Backup saved" => "تم حفظ النسخة الاحتياطية",
        "File Dialog Error" => "تعذّر عرض نافذة الملفات",
        "Vocabulary imported successfully." => "تم استيراد المفردات.",
        "Preferences and vocabulary restored." => "تمت استعادة التفضيلات والمفردات.",
        "This safely restores your previous local snapshot of words, shortcuts, learned choices, and preferences. Export your current setup first if you want to keep both." => {
            "ستُستعاد المفردات والاختصارات والاختيارات والتفضيلات السابقة. صدّر نسخة من إعداداتك الحالية أولًا للاحتفاظ بالنسختين."
        }
        "Previous local backup restored." => "تمت استعادة النسخة المحلية السابقة.",
        "No valid local backup could be read or restored." => {
            "تعذّرت قراءة نسخة محلية صالحة أو استعادتها."
        }
        "Clear learned choices from your active vocabulary? Custom entries stay intact. A local backup may retain older choices." => {
            "هل تريد مسح اختياراتك المحفوظة؟ ستبقى الكلمات المخصصة، وقد تحتفظ النسخة المحلية باختيارات سابقة."
        }
        "Clear Learned" => "مسح الاختيارات",
        "Learned selections cleared." => "تم مسح الاختيارات المحفوظة.",
        "Could Not Reset" => "تعذّرت إعادة الضبط",
        "Repair Preflight Failed" => "تعذّر الفحص قبل الإصلاح",
        "Both 32-bit and 64-bit COM registrations are intact. Verify activation and the installed engine for both architectures without making system changes?" => {
            "التسجيل سليم لنسختي ٣٢ و٦٤ بت. هل تريد التحقق من التفعيل والمحرك دون تغيير النظام؟"
        }
        "Verification Passed" => "نجح التحقق",
        "Language Switch" => "تبديل اللغة",
        "Profile Update Failed" => "تعذّر تحديث اللوحة",
        "Could Not Set Preference" => "تعذّر تعيين التفضيل",
        "Startup Setting Failed" => "تعذّر ضبط بدء التشغيل",
        "Could not save option" => "تعذّر حفظ الخيار",
        "Copy Failed" => "تعذّر النسخ",
        "Press A–Z" => "اضغط حرفًا إنجليزيًا",
        "Checking engine..." => "جارٍ فحص المحرك…",
        "Offline Engine Ready" => "المحرك المحلي جاهز",
        "Engine Unavailable" => "المحرك غير متاح",
        "Unsaved" => "لم يُحفظ",
        "Offline & Ready" => "جاهز دون اتصال",
        "Missing COM" => "التسجيل مفقود",
        "File Missing" => "الملف مفقود",
        "Not registered in Windows COM" => "لم يُسجّل في ويندوز",
        "Re-verify local engine" => "إعادة فحص المحرك المحلي",
        "Click to resume Araglyph in this app" => "انقر لاستئناف أراغليف في هذا التطبيق",
        "Cycle to next unused letter" => "اختيار الحرف المتاح التالي",
        "Indicator position reset to (80, 80)." => "تمت إعادة المؤشر إلى الموقع الافتراضي.",
        "Araglyph enabled under Arabic (Egypt)." => "تم تفعيل أراغليف ضمن العربية (مصر).",
        "Araglyph disabled in switcher. Arabic 101 remains intact." => {
            "تم إخفاء أراغليف مع الاحتفاظ بلوحة العربية ١٠١."
        }
        "Araglyph is now your preferred Arabic (Egypt) keyboard." => {
            "أصبحت أراغليف لوحة المفاتيح المفضلة للعربية (مصر)."
        }
        "Cleared all saved per-app pauses." => "تم استئناف الكتابة في كل التطبيقات.",
        "Inspecting engine integrity, COM registrations, and TSF profiles..." => {
            "جارٍ فحص المحرك وخدمات الكتابة…"
        }
        "Running Verification..." => "جارٍ التحقق…",
        "Refreshing..." => "جارٍ التحديث…",
        "Install the optional Araglyph Language Pack to use this tool." => {
            "ثبّت حزمة اللغة الاختيارية لاستخدام هذه الأداة."
        }
        _ => return None,
    })
}
