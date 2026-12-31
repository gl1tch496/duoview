<p align="center">
  <img src="docs/media/hero-ar.webp" alt="Duoview: هاتفك أصبح شاشة ثانية. حاسوب يعرض الرمز، وهاتف iPhone يعرض شاشة الكمبيوتر." width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>العربية</b>
</p>

<div dir="rtl">

‏Duoview تطبيق مفتوح المصدر للكمبيوتر يحوّل هاتف iPhone أو Android إلى شاشة ثانية. صُمّم للنوافذ الصغيرة مثل الدردشة والموسيقى والمؤقتات والملاحظات. لا تحتاج إلى تثبيت أي تطبيق على الهاتف، ويبقى كل شيء داخل شبكتك المحلية.

> **المشروع في بدايته.** يعمل على Windows، ولم يُختبر حتى الآن إلا مع هواتف تجريبية بالمحاكاة. تحتاج الشاشة الإضافية إلى برنامج تشغيل منفصل. راجع [خارطة الطريق](docs/roadmap.md) (بالإنجليزية).

</div>

<p align="center">
  <img src="docs/media/reel.gif" alt="جولة في Duoview: ربط الهاتف، والتحكم بالكمبيوتر، والتبديل بين الإنجليزية والعربية." width="100%">
</p>

<div dir="rtl">

## ربط هاتف

</div>

<p align="center">
  <img src="docs/media/scan.gif" alt="هاتف iPhone يمسح الرمز، ثم يسمح له الكمبيوتر، فتظهر الشاشة على الهاتف." width="100%">
</p>

<div dir="rtl">

1. صِل الهاتف والكمبيوتر بشبكة Wi-Fi نفسها.
2. اختر **ربط هاتف** في Duoview. إذا سألك جدار حماية Windows، فاسمح لـ Duoview على نوع الشبكة التي تستخدمها.
3. امسح الرمز بكاميرا iPhone أو Android وافتح الرابط.
4. اختر **السماح** على الكمبيوتر.

## ما يمكن للهاتف فعله

</div>

<p align="center">
  <img src="docs/media/arabic.webp" alt="Duoview بالعربية على حاسوب وعلى iPhone، من اليمين إلى اليسار." width="100%">
</p>

<div dir="rtl">

| | |
| --- | --- |
| **اللمس** | نقرة للنقر، وسحب للسحب، وضغط مطوّل للزر الأيمن، وإصبعان للتمرير |
| **لوحة اللمس** | مرّر إصبعك لتحريك الفأرة، وانقر للنقر، وانقر ثم مرّر للسحب |
| **لوحة المفاتيح** | الكتابة في أي تطبيق، مع الرموز التعبيرية والتصحيح التلقائي |
| **الاختصارات** | 27 زرًا، مثل النسخ واللصق وتبديل التطبيق ولقطة الشاشة |
| **الوسائط** | التشغيل والإيقاف والتخطي وتغيير مستوى الصوت |
| **القفل** | قفل الكمبيوتر. يبقى فتحه بكلمة المرور أو رمز PIN على الكمبيوتر |

أنت من يحدد ما يُسمح به للهاتف في صفحة **التحكم**. الهاتف القادر على الكتابة يمكنه فعل كل ما تفعله تقريبًا، فلا تسمح إلا لهاتفك.

## تغيير اللغة

افتح **Settings** (الإعدادات) واختر **العربية**. تنقلب النافذة كلها لتُقرأ من اليمين إلى اليسار، وتتبعها صفحة الهاتف عند المسح التالي.

## التشغيل من المصدر

تحتاج إلى [Node.js](https://nodejs.org) و[pnpm](https://pnpm.io/installation) و[Rust](https://rustup.rs) و[متطلبات Tauri](https://v2.tauri.app/start/prerequisites/). التفاصيل في [النسخة الإنجليزية](README.md#set-up).

</div>

```sh
git clone https://github.com/gl1tch496/duoview.git
cd duoview
pnpm install
pnpm tauri dev
```

<div dir="rtl">

## مبني بواسطة

</div>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="docs/media/stack/rust.svg" width="64" height="64" alt="Rust" title="Rust"></a>
  <a href="https://v2.tauri.app"><img src="docs/media/stack/tauri.svg" width="64" height="64" alt="Tauri 2" title="Tauri 2"></a>
  <a href="https://nextjs.org"><img src="docs/media/stack/nextjs.svg" width="64" height="64" alt="Next.js 16" title="Next.js 16"></a>
  <a href="https://react.dev"><img src="docs/media/stack/react.svg" width="64" height="64" alt="React 19" title="React 19"></a>
  <a href="https://www.typescriptlang.org"><img src="docs/media/stack/typescript.svg" width="64" height="64" alt="TypeScript" title="TypeScript"></a>
  <a href="https://tailwindcss.com"><img src="docs/media/stack/tailwindcss.svg" width="64" height="64" alt="Tailwind CSS 4" title="Tailwind CSS 4"></a>
  <a href="https://webrtc.org"><img src="docs/media/stack/webrtc.svg" width="64" height="64" alt="WebRTC" title="WebRTC"></a>
  <a href="https://pnpm.io"><img src="docs/media/stack/pnpm.svg" width="64" height="64" alt="pnpm" title="pnpm"></a>
</p>

<div dir="rtl">

## الرخصة

‏Duoview مجاني، ويمكنك استخدامه وتعديله ومشاركته بموجب [رخصة MIT](LICENSE). للأيقونات والخطوط شروطها الخاصة، وهي مذكورة في [النسخة الإنجليزية](README.md#license).

تعرض الصور الواجهة الحقيقية مع محتوى تجريبي، أما الهواتف والحاسوب فهي رسوم توضيحية. iPhone علامة تجارية لشركة Apple، وAndroid علامة تجارية لشركة Google. لا علاقة لـ Duoview بأي من الشركتين.

</div>

<br>

<p align="center">
  <img src="docs/media/footer-ar.svg" alt="Duoview: هاتفك أصبح شاشة ثانية" width="100%">
</p>

<p align="center">
  <a href="#top">العودة إلى الأعلى</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">الإبلاغ عن مشكلة</a> ·
  <a href="LICENSE">رخصة MIT</a>
</p>
