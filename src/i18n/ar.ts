import type { Problem } from "@/types/app";
import type { Messages } from "./en";

/** What Duoview was doing, by the words in `AppError::system` in Rust. */
const doing: Record<string, string> = {
  "start video": "بدء الفيديو",
  "use the graphics card": "استخدام بطاقة الرسومات",
  "find the graphics card": "العثور على بطاقة الرسومات",
  "capture the screen": "التقاط الشاشة",
  "read the screen": "قراءة الشاشة",
  "read the screens": "قراءة الشاشات",
  "show the screen": "عرض الشاشة",
  "open the page for the phone": "فتح الصفحة للهاتف",
  "open the video connection": "فتح اتصال الفيديو",
  "keep the connection": "الحفاظ على الاتصال",
  "create the QR code": "إنشاء رمز QR",
  "create a pairing code": "إنشاء رمز الاقتران",
  "start the video encoder": "تشغيل مرمّز الفيديو",
  "prepare a frame": "تجهيز الصورة",
  "encode a frame": "ترميز الصورة",
  "save the settings": "حفظ الإعدادات",
};

/** Keeps a detail in another language from mixing with the Arabic around it. */
const isolate = (text: string) => `\u2068${text}\u2069`;

function describe({ code, message, doing: what, why }: Problem): string {
  const detail = why ? `: ${isolate(why)}` : ".";
  switch (code) {
    case "unknownDesktop":
      return `نظام كمبيوتر غير معروف${detail}`;
    case "noNetwork":
      return "لا توجد شبكة محلية. صِل هذا الكمبيوتر بشبكة Wi-Fi نفسها التي يستخدمها هاتفك.";
    case "codeExpired":
      return "انتهت صلاحية الرمز. اعرض رمزًا جديدًا للمحاولة مجددًا.";
    case "displayMissing":
      return "الشاشة المختارة لم تعد متصلة.";
    case "phoneUnreachable":
      return "تعذر الوصول إلى الهاتف. اسمح لـ Duoview في جدار حماية Windows، وتأكد من أن الجهازين على شبكة Wi-Fi نفسها.";
    case "phoneLeft":
      return "انقطع اتصال الهاتف.";
    case "badOffer":
      return `تعذر على متصفح الهاتف الاتصال${detail}`;
    case "system":
      return what && doing[what] ? `تعذر ${doing[what]}${detail}` : message;
    case "desktopOnly":
      return "هذا يعمل فقط في تطبيق Duoview على الكمبيوتر.";
    default:
      return message;
  }
}

export const ar: Messages = {
  navigation: {
    label: "الرئيسية",
    connect: "الاتصال",
    control: "التحكم",
    displays: "الشاشات",
    devices: "الأجهزة",
    settings: "الإعدادات",
    expand: "توسيع الشريط الجانبي",
    collapse: "طي الشريط الجانبي",
  },
  phones: { ios: "iPhone", android: "Android" },
  connect: {
    title: "الاتصال",
    description: "اربط هاتفًا بهذا الكمبيوتر.",
    heading: "حوّل هاتفك إلى شاشة ثانية",
    text: "اعرض شاشة هذا الكمبيوتر على هاتف iPhone أو Android، واستخدمها باللمس. حاليًا يعرض الهاتف نسخة من شاشة موجودة لديك.",
    start: "ربط هاتف",
    scan: "امسح هذا الرمز",
    code: "رمز لمسحه بهاتفك",
    steps: [
      "استخدم شبكة Wi-Fi نفسها على هاتفك وهذا الكمبيوتر.",
      "وجّه كاميرا iPhone أو Android نحو الرمز وافتح الرابط.",
      "اسمح للهاتف هنا على الكمبيوتر.",
    ],
    firewall: "إذا سألك Windows عن الشبكة، فاسمح لـ Duoview.",
    cancel: "إلغاء",
  },
  approval: {
    title: (phone) => `هل تسمح لهاتف ${phone} هذا بالاتصال؟`,
    sees: (abilities) =>
      abilities ? `سيرى شاشتك ويمكنه ${abilities}.` : "سيرى شاشتك.",
    advice: "لا تسمح إلا لهاتف تحمله بيدك.",
    address: "عنوانه:",
    mouse: "استخدام الفأرة",
    type: "الكتابة في أي تطبيق",
    media: "التحكم بالوسائط",
    lock: "قفل هذا الكمبيوتر",
    allow: "السماح",
    deny: "عدم السماح",
  },
  phone: {
    connected: "متصل",
    starting: "جارٍ تشغيل الصورة",
    disconnect: "قطع الاتصال",
    address: "العنوان",
    size: "حجم الصورة",
    frames: "الإطارات في الثانية",
    data: "البيانات",
    delay: "تأخر الشبكة",
    measuring: "جارٍ القياس",
    encoder: "مرمّز الفيديو",
    graphicsCard: "بطاقة الرسومات",
    processor: "المعالج",
    note: "ينخفض معدل الإطارات عندما لا يتحرك شيء على الشاشة.",
  },
  control: {
    title: "التحكم",
    description: "ما يمكن لهاتفك فعله على هذا الكمبيوتر.",
    touch: "اللمس ولوحة اللمس",
    touchDetail: "استخدام الفأرة والتمرير واختيار الشاشة التي يعرضها الهاتف.",
    keyboard: "لوحة المفاتيح والاختصارات",
    keyboardDetail:
      "الكتابة في أي تطبيق، والتبديل بين النوافذ، والنسخ واللصق، والمزيد.",
    media: "الوسائط والصوت",
    mediaDetail: "التشغيل والإيقاف والتخطي وتغيير مستوى الصوت.",
    lock: "قفل الكمبيوتر",
    lockDetail: "يبقى فتح القفل بكلمة المرور أو رمز PIN هنا على الكمبيوتر.",
    connected:
      "هاتفك متصل. اضغط «التحكم» عليه لفتح لوحة المفاتيح والاختصارات ولوحة اللمس. تُطبَّق التغييرات هنا فورًا.",
    disconnected:
      "اربط هاتفك، ثم اضغط «التحكم» عليه لفتح لوحة المفاتيح والاختصارات ولوحة اللمس.",
    onPicture: "على الصورة",
    asTrackpad: "كلوحة لمس",
    tap: "نقرة",
    drag: "سحب",
    hold: "ضغط مطوّل",
    twoFingers: "إصبعان",
    slide: "تمرير الإصبع",
    tapSlide: "نقرة ثم تمرير",
    twoTap: "نقرة بإصبعين",
    twoSlide: "تمرير بإصبعين",
    clickThere: "النقر في المكان نفسه",
    click: "نقر",
    dragging: "سحب",
    rightClick: "نقر بالزر الأيمن",
    scroll: "تمرير الصفحة",
    move: "تحريك الفأرة",
  },
  displays: {
    title: "الشاشات",
    description: "اختر الشاشة التي يعرضها هاتفك.",
    legend: "الشاشة المعروضة على الهاتف",
    missing: "الشاشة التي اخترتها غير متصلة. اختر شاشة أخرى لعرضها على هاتفك.",
    main: "الشاشة الرئيسية",
    shown: "على هاتفك",
    willShow: "ستُعرض",
    extra: "شاشة إضافية",
    extraDetail:
      "لاستخدام هاتفك كشاشة إضافية، يحتاج Windows إلى برنامج تشغيل لشاشة افتراضية، ولا يثبّته Duoview. تظهر شاشته في هذه القائمة مثل غيرها.",
  },
  devices: {
    title: "الأجهزة",
    description: "الهاتف المتصل بهذا الكمبيوتر.",
    empty: "لا توجد هواتف متصلة",
    emptyDetail:
      "اربط هاتف iPhone أو Android وسيظهر هنا. يمكن ربط هاتف واحد في كل مرة.",
    go: "الذهاب إلى الاتصال",
  },
  settings: {
    title: "الإعدادات",
    description: "اللغة، وشكل الصورة على هاتفك.",
    language: "اللغة",
    languageDetail: "تنطبق أيضًا على صفحة الهاتف عند المسح التالي.",
    quality: "جودة الصورة",
    smooth: "سلسة",
    smoothDetail: "حتى 1280 بكسل، لشبكات Wi-Fi البطيئة",
    balanced: "متوازنة",
    balancedDetail: "حتى 1920 بكسل",
    sharp: "حادة",
    sharpDetail: "حتى 2560 بكسل، لشبكات Wi-Fi السريعة",
    about: "حول التطبيق",
    app: "التطبيق",
    version: "الإصدار",
    system: "نظام الكمبيوتر",
  },
  problem: describe,
};
