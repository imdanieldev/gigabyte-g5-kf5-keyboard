# GIGABYTE RGB Studio

یک بازنویسی بومی و مدرن از قسمت کنترل نور کیبورد **GIGABYTE CENTER** با Rust، `eframe` و `egui` است. برنامه برای ارتباط با سخت‌افزار، executable یا DLL شرکت GIGABYTE را بارگذاری نمی‌کند؛ ارتباط مستقیماً از طریق ACPI device interface و IOCTL انجام می‌شود.

## تغییرات اصلی

- رابط کاملاً جدید با `egui` به‌جای Win32/GDI؛ تم‌های تیره و روشن با دکمهٔ Light mode/Dark mode و shortcut `Ctrl+L`، کارت‌ها و پیش‌نمایش زنده.
- رنگ‌پیکر مدرن خود `egui` به‌جای `ChooseColorW`، به‌همراه پالت سریع شامل **سفید خالص، سفید گرم، رنگ‌های رنگی و مشکی**.
- چیدمان سه‌ستونه در پنجرهٔ عریض و چیدمان تک‌ستونه با اسکرول در پنجرهٔ کوچک؛ پیش‌نمایش کیبورد با clipping و محاسبهٔ پویا از خروج کلیدها از کادر جلوگیری می‌کند.
- بدون کنسول هنگام اجرای GUI؛ خطای startup در یک message box بومی ویندوز نمایش داده می‌شود.
- خواندن دستگاه فقط هنگام startup و دکمهٔ **Read again** انجام می‌شود؛ ری‌پاینت رابط باعث readback نمی‌شود.
- انیمیشن تا ۲۰ فریم بر ثانیه، با حذف فریم‌های تکراری و بدون reassert دوره‌ای DCHU.
- کنترل ورودی برای ۴۰۰ میلی‌ثانیهٔ اول پس از اولین فریم غیرفعال است تا کلیک تصادفی روی پنجرهٔ تازه‌بازشده سخت‌افزار را تغییر ندهد.

## افکت‌ها

برای کیبوردهای تک‌ناحیه (`6` و `22`) فقط افکت‌های meaningful در رابط نمایش داده می‌شوند:

- **Static** — رنگ ثابت و آرام
- **Spectrum** — تغییر پیوسته و آرام رنگ‌ها
- **Breathing** — نبض نرم رنگ انتخابی
- **Aurora** — جابه‌جایی نرم پالت aurora
- **Ocean** — پالت آبی-سبز اقیانوسی
- **Pulse** — نبض نئون نرم

افکت‌های فضایی مانند Wave و Dance و افکت‌های چشمک‌زن مانند Flash برای layout تک‌ناحیه مخفی هستند. برای دستگاه سه‌ناحیه (`2`) کنترل نواحی و افکت‌های اضافی نیز در backend حفظ شده است.

سرعت انیمیشن از `0.25x` تا `2x` قابل تنظیم است. **Auto-off** اختیاری با بازهٔ `5` تا `300` ثانیه، به‌صورت host-side بک‌لایت را خاموش می‌کند؛ این یک تایمر firmware نیست.

## رفتار امن و اعمال تنظیمات

1. برنامه هنگام بازشدن وضعیت فعلی را یک‌بار می‌خواند.
2. رنگ، brightness یا افکت را انتخاب کنید؛ این کار هنوز نوشته‌ای به دستگاه انجام نمی‌دهد.
3. **Apply color / Start effect** را بزنید. static با یک apply و انیمیشن با فریم‌های رنگ نرم‌افزاری اجرا می‌شود.
4. **Stop effect** حالت static را بازمی‌گرداند. **Read again** وضعیت واقعی دستگاه را دوباره می‌خواند.
5. اگر انیمیشن هنگام بستن پنجره فعال باشد، تلاش می‌شود حالت static بازگردانده شود.

قبل از آزمایش روی یک دستگاه مهم، از تنظیمات فعلی backup داشته باشید. اگر نوشتن وسط کار با خطا مواجه شود، برنامه خطا را نمایش می‌دهد.

## سازگاری و محدودیت‌ها

این نسخه روی لپ‌تاپ **GIGABYTE G5 KF5** با ACPI device `CLV0001` آزمایش شده است.

| نوع کیبورد | وضعیت |
| --- | --- |
| RGB تک‌ناحیه (`6`, `22`) | رابط و انیمیشن یک‌ناحیه؛ نوع `6` آزمایش شده است |
| Three-zone RGB (`2`) | کنترل نواحی پشتیبانی می‌شود؛ روی سخت‌افزار فعلی تست نشده است |
| White backlight (`1`) | پیاده‌سازی شده است؛ روی سخت‌افزار RGB فعلی تست نشده است |
| Per-key RGB (`3`, `19`, `35`, `51`, `243`) | تشخیص داده می‌شود، اما کنترل per-key پیاده‌سازی نشده است |
| Logo / light bar | فقط در صورت گزارش capability توسط firmware نمایش داده می‌شوند؛ روی دستگاه تست false بودند |

سفید بودن لزوماً به white-backlight hardware نیاز ندارد؛ روی کیبورد RGB می‌توان رنگ `(255,255,255)` را با همان کانال رنگ ارسال کرد. برای مدل‌های دیگر ممکن است رجیسترها یا پروتکل متفاوت باشد. per-key RGB و افکت‌های light bar جداگانه نیاز به بازمهندسی دارند.

## پیش‌نیازها

- Windows 10 یا 11
- Rust stable و target زیر:

  ```text
  x86_64-pc-windows-gnu
  ```

- MinGW-w64 GCC به‌همراه `gcc` و `ld` در `PATH`
- دستگاه ACPI کیبورد باید از طریق interface GUID قابل enumeration باشد
- dependencies با Cargo از crates.io دریافت می‌شوند (`eframe 0.31` با renderer `glow`)

## بیلد و اجرا

در PowerShell:

```powershell
rustup target add x86_64-pc-windows-gnu
rustup run stable-x86_64-pc-windows-gnu cargo build --release --target x86_64-pc-windows-gnu
.\target\x86_64-pc-windows-gnu\release\gigabyte-rgb-studio.exe
```

برای اجرا در حین توسعه:

```powershell
rustup run stable-x86_64-pc-windows-gnu cargo run --target x86_64-pc-windows-gnu
```

در محیط توسعهٔ فعلی، MinGW محلی در `.analysis/toolchain/winlibs/mingw64/bin` است؛ اگر GCC سیستم در `PATH` نیست، آن مسیر را به `PATH` اضافه کنید. پوشهٔ `.analysis` فقط برای تحلیل و ابزارهای موقت است و برای اجرای برنامه لازم نیست.

## تست

```powershell
rustup run stable-x86_64-pc-windows-gnu cargo test --target x86_64-pc-windows-gnu
rustup run stable-x86_64-pc-windows-gnu cargo run --bin probe --target x86_64-pc-windows-gnu
```

`probe` فقط دستگاه را open و state/capabilities را read می‌کند و هیچ نوشته‌ای انجام نمی‌دهد.

## GitHub Actions و Releases

فایل [windows-release.yml](.github/workflows/windows-release.yml) روی هر push به `main` و هر pull request، با toolchain پایدار MSVC روی `windows-latest` تست و بیلد release می‌گیرد و executable را به‌عنوان artifact آپلود می‌کند.

برای انتشار در بخش **Releases**، یک تگ با پیشوند `v` بسازید، برای مثال:

```powershell
git tag v0.2.0
git push origin v0.2.0
```

بعد از موفقیت بیلد، workflow فایل `gigabyte-rgb-studio.exe` را در release مربوط به همان تگ منتشر می‌کند. push معمولی به `main` release تکراری ایجاد نمی‌کند.

## ساختار پروژه

```text
src/
  main.rs       GUI entry point، بدون کنسول و message box برای خطای startup
  ui.rs         رابط responsive egui، color picker و پیش‌نمایش
  app.rs        state، انیمیشن، سرعت، Auto-off و serializing device access
  effects.rs    تولید pure فریم‌های افکت‌ها
  device.rs     enumeration، IOCTL و DCHU backend
  keyboard.rs   parsing، encoding و منطق pure کیبورد
  bin/probe.rs  پروب read-only سخت‌افزار
```

جزئیات فنی، یافته‌های تحقیق و مقادیر پروتکل در [REVERSE_ENGINEERING.md](REVERSE_ENGINEERING.md) آمده است.

## تأییدهای انجام‌شده

- ۱۲ unit test پاس شد، شامل یکنواخت بودن افکت‌ها روی کیبورد یک‌ناحیه و فیلتر افکت‌های نامناسب.
- بیلد release با PE subsystem برابر Windows GUI ساخته شد؛ executable حدود ۳٫۹ مگابایت است.
- در آزمون محلی release، working set در حالت idle حدود ۹۰٫۵ MiB بود و در ۳ ثانیه CPU delta برابر صفر اندازه‌گیری شد.
- رابط release در عرض عریض، ۸۰۰، ۷۰۰ و ۶۰۰ پیکسل و در هر دو تم اجرا و بررسی بصری شد؛ پیش‌نمایش داخل کادر می‌ماند.
- فایل workflow با `actionlint` اعتبارسنجی شد.
- روی سخت‌افزار: white readback، افکت‌های Smooth، Breath، Aurora، Ocean و Pulse و auto-off با موفقیت آزمایش شد.
- بعد از آزمون‌ها صفحهٔ settings با backup اولیه byte-for-byte بازگردانی و SHA256 آن تأیید شد:
  `373aaec50423702d66ce254a3749815e5f05d4e014b87c45fc2b0f5b7a597a96`.
