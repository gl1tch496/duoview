// The Arabic texts of the phone's page, found by their English ones. The computer
// serves the page with lang="ar" when the app is in Arabic, see pairing.rs.
"use strict";

const arabic = {
  // The page
  "Try again": "حاول مجددًا",
  Control: "التحكم",
  Menu: "القائمة",
  "Control the computer": "التحكم بالكمبيوتر",
  Close: "إغلاق",
  "Full screen": "ملء الشاشة",
  "Leave full screen": "الخروج من ملء الشاشة",
  "Full screen, only to watch": "ملء الشاشة، للمشاهدة فقط",
  "This browser refused full screen": "رفض المتصفح ملء الشاشة",
  "Fill, cut edges": "تعبئة مع قص الحواف",
  "Show another screen": "عرض شاشة أخرى",
  Disconnect: "قطع الاتصال",
  // Connecting
  Connecting: "جارٍ الاتصال",
  "Finding your computer.": "جارٍ البحث عن الكمبيوتر.",
  "Starting the picture.": "جارٍ تشغيل الصورة.",
  "Allow this phone": "اسمح لهذا الهاتف",
  "Answer the question on your computer.": "أجب عن السؤال على الكمبيوتر.",
  Disconnected: "انقطع الاتصال",
  "Scan a new code on your computer to connect again.":
    "امسح رمزًا جديدًا من الكمبيوتر للاتصال مجددًا.",
  "Could not reach your computer": "تعذر الوصول إلى الكمبيوتر",
  "Check that both are on the same Wi-Fi, then try again.":
    "تأكد من أن الجهازين على شبكة Wi-Fi نفسها، ثم حاول مجددًا.",
  "Open this on your phone": "افتح هذه الصفحة على هاتفك",
  "Duoview works with iPhone and Android.": "يعمل Duoview مع iPhone وAndroid.",
  "This code has expired": "انتهت صلاحية هذا الرمز",
  "Show a new code on your computer and scan it.":
    "اعرض رمزًا جديدًا على الكمبيوتر وامسحه.",
  "Another phone is connecting": "هاتف آخر يتصل الآن",
  "Try again in a moment.": "حاول مجددًا بعد لحظات.",
  "Not allowed": "غير مسموح",
  "The request was turned down on the computer.": "رُفض الطلب على الكمبيوتر.",
  "This browser is not supported": "هذا المتصفح غير مدعوم",
  "Update it, or try another browser.": "حدّثه أو جرّب متصفحًا آخر.",
  // The control panel. Names printed on keys, such as Ctrl, stay as they are.
  Keyboard: "لوحة المفاتيح",
  Shortcuts: "الاختصارات",
  Media: "الوسائط",
  Trackpad: "لوحة اللمس",
  "Type here to type on the computer": "اكتب هنا ليظهر النص على الكمبيوتر",
  "Type on the computer": "الكتابة على الكمبيوتر",
  Space: "مسافة",
  Backspace: "حذف للخلف",
  Delete: "حذف",
  Left: "يسار",
  Right: "يمين",
  Up: "أعلى",
  Down: "أسفل",
  Start: "ابدأ",
  "Switch app": "تبديل التطبيق",
  "All windows": "كل النوافذ",
  Desktop: "سطح المكتب",
  Copy: "نسخ",
  Cut: "قص",
  Paste: "لصق",
  "Select all": "تحديد الكل",
  Undo: "تراجع",
  Redo: "إعادة",
  Save: "حفظ",
  Find: "إيجاد",
  Files: "الملفات",
  Search: "بحث",
  Settings: "الإعدادات",
  Screenshot: "لقطة شاشة",
  "New tab": "تبويب جديد",
  "Close tab": "إغلاق التبويب",
  "Next tab": "التبويب التالي",
  Reload: "إعادة تحميل",
  Back: "رجوع",
  Forward: "تقدم",
  "Zoom in": "تكبير",
  "Zoom out": "تصغير",
  "Task manager": "مدير المهام",
  "Close window": "إغلاق النافذة",
  Previous: "السابق",
  "Play or pause": "تشغيل أو إيقاف",
  Next: "التالي",
  Quieter: "خفض الصوت",
  Mute: "كتم الصوت",
  Louder: "رفع الصوت",
  "Lock the computer": "قفل الكمبيوتر",
};

const inArabic = document.documentElement.lang === "ar";

/** The text in the language of the page. */
function t(english) {
  return (inArabic && arabic[english]) || english;
}

/** Translates what index.html contains. The scripts translate what they add. */
function translatePage() {
  if (!inArabic) return;
  for (const element of document.querySelectorAll("body *")) {
    if (element.childElementCount === 0) {
      element.textContent = t(element.textContent.trim());
    }
    for (const name of ["aria-label", "placeholder"]) {
      const value = element.getAttribute(name);
      if (value) element.setAttribute(name, t(value));
    }
  }
}
translatePage();
