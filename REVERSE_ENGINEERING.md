# Reverse-engineering notes

این سند خلاصهٔ یافته‌های فنی است که برای بازنویسی کنترل بک‌لایت استفاده شده‌اند. فایل‌های decompiled و ابزارهای تحلیل در `.analysis` قرار دارند و جزء فایل‌های deliverable نیستند؛ برنامه برای بیلد یا اجرا به آنها وابسته نیست.

## 1. Device discovery

- Device interface GUID:

  ```text
  86994c74-ad43-4812-b7e7-0c420b5c5fd7
  ```

- مسیر device روی دستگاه تست:

  ```text
  \\?\ACPI#CLV0001#1#{86994c74-ad43-4812-b7e7-0c420b5c5fd7}
  ```

- enumeration با `CM_Get_Device_Interface_List_SizeW` و `CM_Get_Device_Interface_ListW` انجام می‌شود.
- باز کردن دستگاه با `CreateFileW` و ارتباط با `DeviceIoControl` انجام می‌شود.

## 2. IOCTLها

| Operation | IOCTL |
| --- | --- |
| Read/write ACPI application settings | `0x0032240c` |
| DCHU/WMI command | `0x00322400` |

مقادیر کامل 32 بیتی هستند؛ شیفت دادن این ثوابت خطای رایج در پیاده‌سازی ابتدایی بود و با پروب سخت‌افزار اصلاح شد.

### Settings read

- کل فضای settings: `0x1000` بایت
- stride هر page: `256` بایت
- ورودی `DeviceIoControl`: 12 بایت
- در offset `4` مقدار little-endian `0x10000000` قرار می‌گیرد.
- دادهٔ requested در output از offset `page * 256 + offset` خوانده می‌شود.

### Settings write

- اندازهٔ input: `0x1008` بایت
- dword `1` در offset `0`
- u16 absolute offset (`page * 256 + offset`) در offset `4`
- u16 طول داده در offset `6`
- داده در offset `8`

### DCHU packet

- اندازهٔ input: `0x420` بایت
- اندازهٔ output: `0x40c` بایت
- GUID packet در offset `0` (به byte order ویندوز)
- `_DSM` در offset `20`
- command u32 در offset `24`
- `0x0104` در offset `28`
- `0x01000002` در offset `30`
- payload در offset `34`، حداکثر 256 بایت
- GUID منطقی packet:

  ```text
  93f224e4-fbdc-4bbf-add6-db71bdc0afad
  ```

## 3. Keyboard settings registers

همهٔ رجیسترهای زیر روی page `2` هستند.

| Offset | معنی |
| --- | --- |
| `4` | keyboard type |
| `32` | mode |
| `35` | brightness |
| `80` | enabled/status |
| `81..83` | all-zone RGB |
| `84` | left enabled |
| `85..87` | left RGB |
| `88` | middle enabled |
| `89..91` | middle RGB |
| `92` | right enabled |
| `93..95` | right RGB |
| `96` | touchpad enabled |
| `97..99` | touchpad RGB |
| `100` | logo enabled |
| `101..103` | logo RGB |
| `104` | light-bar enabled |
| `105..107` | light-bar RGB |

انواع تشخیص‌داده‌شده:

```text
1       white backlight
2/6/22  RGB backlight (layout depends on model)
3/19/35/51/243  per-key RGB (detected, not implemented)
```

## 4. Brightness and effects

Brightness levelهای RGB:

| Level | Firmware value |
| --- | --- |
| 1 | 47 |
| 2 | 95 |
| 3 | 143 |
| 4 | 191 |

DCHU command `103` با payload چهار بایت little-endian از فرمول زیر ساخته می‌شود:

```text
-201326592 + firmware_value
```

ثوابت افکت‌های بازیابی‌شده از IL vendor:

| Effect | Command value |
| --- | --- |
| Random | `0x70000000` |
| Breath | `0x1002A000` |
| Cycle | `0x33010000` |
| Wave | `0xB0000000` |
| Dance | `0x80000000` |
| Tempo | `0x90000000` |
| Flash | `0xA0000000` |

برای Breath، IL دقیق `0xA000 | (2 << 16) | 0x10000000` است؛ بنابراین مقدار نهایی `0x1002A000` است.

## 5. Color commands

برای keyboard type `6` و `22`، payload رنگ به شکل زیر encoding می‌شود:

```text
(part_code << 24) | (blue << 16) | (red << 8) | green
```

`part_code` برای left/middle/right به ترتیب `0xf0`، `0xf1` و `0xf2` است. logo و light bar به ترتیب `0xf6` و `0xf3` هستند. برای انواع دیگر، component blue به بازهٔ تقریبی `0..200` scale می‌شود.

## 6. Capabilities

- command `96` و command `122` از DCHU خوانده می‌شوند.
- در مقدار command `122`:
  - bit `18`: logo support
  - bit `12`: light-bar support
- روی دستگاه تست مقدار command `122` برابر `0x70020053` بود و هر دو capability false بودند.

## 7. Zone layout and host-rendered effects

The WMI keyboard-info buffer and the vendor UI show an important distinction:

- KB type `6` is a **single full-keyboard channel**. The three protocol color
  subcommands (`0xf0`, `0xf1`, `0xf2`) must not be presented as independent
  physical zones on this model.
- KB type `2` is the three-zone variant.
- KB type `22` is handled as a full-keyboard layout in this version; it has not
  been hardware-tested here.

The original firmware effect commands are recovered above, but they are not
reliable on every Insyde revision. The application therefore renders dynamic
effects itself and sends ordinary color frames to DCHU command `103` at up to
20 FPS. The frame encoder remains `[G, R, B, subcommand]` for KB type 6/22.
Duplicate frames are skipped and there is no periodic device readback or
periodic RGB-mask reassert in the repaint loop.

For KB type 6/22 the UI exposes only Static, Spectrum (the former Smooth),
Breathing, Aurora, Ocean and Pulse. Spatial effects such as Wave and Dance and
flash-like effects are intentionally hidden on this one-zone layout. The
zoned backend retains the other recovered modes for type 2 hardware. Speed is
a multiplier from 0.25x to 2x. Auto-off is a host-side timer from 5 to 300
seconds and turns the backlight off while the app is running; it is not a
firmware sleep-timer setting.

Research references consulted for compatible Clevo/Insyde animation approaches:

- `https://github.com/Leoabenezer/machenike-clevo-keyboard-rgb`
- `https://github.com/Bima565/Pongo-Clevo-Insyde-Keyboard-Effects`

These projects were used as protocol/effect research references, not loaded or
linked by this application.

## 8. Verification notes

آزمایش‌های زیر روی سخت‌افزار محلی انجام شده‌اند:

1. read-only probe با موفقیت type `6` و وضعیت فعلی سخت‌افزار را خواند.
2. ۱۲ unit test پاس شدند، از جمله یکنواخت بودن افکت‌ها روی layout یک‌ناحیه و فیلتر افکت‌های نامناسب.
3. Apply/read-back، رنگ سفید و brightness با backup byte-for-byte آزمایش شد.
4. افکت‌های Smooth، Breath، Aurora، Ocean و Pulse با تغییر واقعی فریم‌ها و بدون خطای DCHU آزمایش شدند.
5. auto-off روی ۵ ثانیه آزمایش و خاموشی بک‌لایت تأیید شد.
6. بیلد release با PE subsystem برابر Windows GUI اجرا شد و چیدمان عریض و narrow بررسی بصری شد.
7. در حالت idle، working set حدود ۹۰٫۵ MiB و CPU delta در ۳ ثانیه صفر اندازه‌گیری شد.
8. بعد از تست، صفحهٔ settings با backup اولیه byte-for-byte بازگردانی شد و SHA256 برابر `373aaec50423702d66ce254a3749815e5f05d4e014b87c45fc2b0f5b7a597a96` شد.
9. white backlight روی سخت‌افزار متفاوت و افکت‌های zoned روی نوع `2` تست نشده‌اند؛ رفتار آنها با تست pure و مسیر مشترک رنگ بررسی شده است.

## 9. Deliberate scope boundary

این پروژه یک reverse-engineering کامل از تمام GIGABYTE CENTER نیست. فقط قسمت بک‌لایت کیبورد و backend مربوط به آن بازنویسی شده است. per-key RGB، light-bar اختصاصی و سایر ماژول‌های ControlCenter در این نسخه پیاده‌سازی نشده‌اند.
