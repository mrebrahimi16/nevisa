# Nevisa (نویسا)

[English](README.md) | [فارسی](README.fa.md)

[![Download latest release](https://img.shields.io/badge/Download-latest%20release-00756c)](https://github.com/mrebrahimi16/nevisa/releases/latest)
[![Desktop CI](https://github.com/mrebrahimi16/nevisa/actions/workflows/desktop.yml/badge.svg?event=push)](https://github.com/mrebrahimi16/nevisa/actions/workflows/desktop.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20macOS-2563eb)
![Language](https://img.shields.io/badge/Language-Rust-b7410e)
![Offline](https://img.shields.io/badge/Offline-100%25-00756c)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-6454ab)](LICENSE)

**صدای شما. واژه‌های شما. دستگاه شما.**

نویسا گفتار فارسی و انگلیسی را در ویندوز، لینوکس و مک به متن تبدیل می‌کند. بازشناسی گفتار با [TinyASR](https://github.com/dkaraush/tinyasr) و تشخیص فعالیت گفتاری با [Silero VAD](https://github.com/snakers4/silero-vad) انجام می‌شود. پردازش آفلاین است و صدا به سرویس خارجی فرستاده نمی‌شود.

کتابخانهٔ بازشناسی گفتار و هر دو مدل فشرده در مخزن موجودند. اگر کد منبع را دریافت کرده‌اید، بخش [ساخت از کد منبع](#ساخت-از-کد-منبع) را بخوانید. اگر پوشهٔ آمادهٔ برنامه را دارید، به راهنمای سیستم‌عامل خود بروید.

## امکانات هر سیستم‌عامل

| سیستم‌عامل | رابط و ورودی صدا | وضعیت آزمون |
| --- | --- | --- |
| ویندوز ۶۴ بیتی | Win32، WinMM و میانبر Ctrl+Alt+D | ساخته و آزمایش شده است |
| اوبونتو با GNOME | GTK 3، AT-SPI و PulseAudio یا PipeWire | نسخهٔ بومی جدید در انتظار آزمایش روی لینوکس است |
| macOS | AppKit، Audio Queue و Accessibility | آزمایشی است. **برنامهٔ مک را آزمایش نکرده‌ام.** |

در هر سه نسخه، موتور تشخیص گفتار و خط فرمان با Rust نوشته شده‌اند. تشخیص خودکار زبان، انتخاب فارسی یا انگلیسی، تنظیم مکث و کپی متن در پنل در دسترس‌اند. اجرای برنامه نیازی به Python ندارد.

## ویندوز

برای باز کردن پنل، روی `Nevisa.exe` دوبار کلیک کنید. هنگام جابه‌جایی، پوشهٔ `models` را کنار آن نگه دارید. رابط گرافیکی، خط فرمان و موتور بازشناسی در همین فایل اجرایی ۶۴ بیتی قرار دارند. کاربر به نصب Python یا Rust نیاز ندارد. چون برنامه از ورودی و خروجی ترمینال هم پشتیبانی می‌کند، هنگام اجرا ممکن است پنجرهٔ کنسول لحظه‌ای دیده شود.

![پنل ویندوز با راهنمای شناور، تنظیمات دیکته و دکمهٔ تبدیل فایل به متن](assets/windows-panel.png)

برای دیدن راهنما، نشانگر را روی کنترل نگه دارید یا با صفحه‌کلید روی آن تمرکز کنید. عنوان و علامت سؤال کنار **Language** و **Pause** هم راهنما دارند.

1. در **Sound settings** میکروفون پیش‌فرض را انتخاب کنید و دسترسی برنامه‌های دسکتاپ به میکروفون را فعال کنید.
2. پیش از ضبط، زبان و مدت مکث را از فهرست‌های **Language** و **Pause** انتخاب کنید.
3. مکان‌نما را در کادر مقصد قرار دهید و **Ctrl+Alt+D** یا **Start recording** را بزنید. هنگام صحبت همان کادر را فعال نگه دارید.
4. برای پایان ضبط دوباره میانبر را بزنید یا روی **Stop recording** کلیک کنید. پیش از بستن برنامه صبر کنید تا پردازش آخرین عبارت تمام شود.

| کنترل | کاربرد |
| --- | --- |
| Language | در حالت **Auto** برنامه زبان را از روی گفتار تشخیص می‌دهد و می‌تواند در طول ضبط بین فارسی و انگلیسی جابه‌جا شود. برای عبارت‌های کوتاه یا مبهم می‌توانید **English** یا **Persian** را مستقیم انتخاب کنید. |
| Pause | مدت سکوتی است که پایان یک عبارت را مشخص می‌کند. گزینه‌ها ۰٫۵، ۱، ۲ و ۳ ثانیه هستند. مقدار پیش‌فرض ۱ ثانیه است. مکث کوتاه ممکن است جمله را به چند قسمت بشکند. پردازش صدا نیز زمان می‌برد. |
| Dot mode | نشانگر را روی نقطه ببرید تا نوار باز شود. برای شروع روی میکروفون و برای توقف روی مربع قرمز کلیک کنید. هنگام ضبط، میله‌ها شدت صدا را نشان می‌دهند و هنگام پردازش عبارت آخر، نشانگر آبی می‌چرخد. برای جابه‌جایی نوار را بکشید. برای بازگرداندن پنل روی نماد پنجره کلیک کنید یا روی نوار کلیک راست کنید. |
| Copy | متن کامل را کپی می‌کند. اگر درج خودکار متوقف شد یا ویرایشگر ورودی را نپذیرفت، از این دکمه استفاده کنید. |

پیش از ارسال هر عبارت به‌صورت ورودی یونیکد، برنامه پنجره و کنترل فعال را با مقصد اولیه مقایسه می‌کند. اگر مقصد تغییر کرده باشد یا ارسال ناموفق باشد، درج خودکار تا پایان آن نوبت متوقف می‌شود. بعضی ویرایشگرها برای چند کادر از یک کنترل مشترک استفاده می‌کنند. برنامه‌هایی که با دسترسی مدیر اجرا شده‌اند ممکن است ورودی را نپذیرند.

اگر برنامه میکروفون را پیدا نکرد، در **Sound settings** ورودی پیش‌فرض را انتخاب کنید و دوباره **Start recording** را بزنید.

### تبدیل فایل صوتی به متن

1. در فهرست **Language** گزینهٔ **Auto**، **English** یا **Persian** را انتخاب کنید. تنظیم **Pause** فقط برای ضبط از میکروفون است.
2. روی **Transcribe file…** کلیک کنید و یک فایل صوتی انتخاب کنید. پنل مدت صدای پردازش‌شده را نشان می‌دهد. برای توقف پردازش روی **Cancel** کلیک کنید.
3. در پنجرهٔ **Save transcript** محل ذخیرهٔ فایل متنی با پسوند `.txt` و کدگذاری UTF-8 را انتخاب کنید. مثلاً برای `meeting.wav` نام `meeting.txt` پیشنهاد می‌شود. ویندوز پیش از جایگزین کردن فایل موجود از شما تأیید می‌گیرد. اگر پنجرهٔ ذخیره را ببندید، همچنان می‌توانید متن را با **Copy** بردارید.

هنگام تبدیل فایل، متن در پنجرهٔ فعال تایپ نمی‌شود. می‌توانید فایل‌های WAV، MP3، M4A، AAC، FLAC و WMA را انتخاب کنید. امکان خواندن هر فایل به کدک‌های موجود در Windows Media Foundation بستگی دارد. اگر گفتاری تشخیص داده نشود، فایلی ساخته نمی‌شود.

## اوبونتو با GNOME

پس از استخراج بایگانی، در پوشهٔ برنامه دستور `./Nevisa` را اجرا کنید. برای نصب بستهٔ دبیان از `sudo apt install ./nevisa_0.1.2_amd64.deb` و سپس `nevisa` استفاده کنید. برای ضبط به PulseAudio یا PipeWire همراه با pipewire-pulse نیاز دارید. پنل در نشست Wayland به‌طور پیش‌فرض از XWayland استفاده می‌کند.

برای تعریف میانبر سراسری در تنظیمات GNOME دستور `/usr/bin/nevisa --toggle` یا مسیر کامل فایل اجرایی همراه با `--toggle` را وارد کنید. پس از اجرای برنامه کادر مقصد را انتخاب کنید. اگر AT-SPI امکان درج متن را نداد، از Copy استفاده کنید.

## مک

برنامهٔ `Nevisa.app` را باز کنید و اجازهٔ دسترسی به میکروفون را بدهید. برای درج خودکار متن، در تنظیمات Privacy & Security، بخش Accessibility را فعال کنید. در صورت ناسازگاری ویرایشگر از Copy استفاده کنید. این نسخه فقط امضای محلی دارد و تأیید اپل را نگرفته است. ممکن است Gatekeeper اجرای آن را مسدود کند.

## خط فرمان

در ویندوز از `.\\Nevisa.exe`، در لینوکس از `./Nevisa` و در مک از `./Nevisa.app/Contents/MacOS/Nevisa` استفاده کنید.

```sh
./Nevisa --cli --lang en
./Nevisa --cli --lang fa --wav speech.wav
./Nevisa --cli --file speech.wav --lang auto --output transcript.txt
```

برای توقف ضبط Enter را بزنید. ورودی WAV باید تک‌کاناله، ۱۶ کیلوهرتز و PCM شانزده‌بیتی باشد. گزینهٔ `--file` در ویندوز قالب‌های صوتی پشتیبانی‌شده در سیستم را هم می‌خواند. برنامه فایل موجود را بازنویسی نمی‌کند.

## معماری

مدل‌ها، پردازش پیوسته، خط فرمان و مدیریت فایل بین سه سیستم مشترک‌اند. TinyASR حداکثر از چهار رشته استفاده می‌کند. کد ویندوز در `src/windows` قرار دارد. کنترل‌کنندهٔ Rust در `src/desktop` با رابط GTK به زبان C و AppKit به زبان Objective-C ارتباط دارد. نقطهٔ شناور، انتخاب پوسته و پنجرهٔ تبدیل فایل مخصوص ویندوز هستند.

## ساخت از کد منبع

برای ساخت از Rust با پشتیبانی از ویرایش ۲۰۲۴ استفاده کنید. در ویندوز دستورات را در Git Bash با MinGW و windres یا محیط MSVC با rc.exe اجرا کنید. در لینوکس به بسته‌های `build-essential pkg-config libgtk-3-dev libatspi2.0-dev libpulse-dev` و در مک به ابزار خط فرمان Xcode نیاز دارید.

از ریشهٔ مخزن اجرا کنید. Cargo برنامه را می‌سازد و دستورات بعدی مدل‌ها را برای اجرا آماده می‌کنند. پیش از جایگزینی نسخهٔ قبلی برنامه را ببندید.

```bash
set -e
cargo build --release --locked --offline
cargo test --release --locked --offline
out=dist/Nevisa
mkdir -p "$out/assets" "$out/models"
cp README.md README.fa.md LICENSE "$out/"
cp assets/windows-panel.png "$out/assets/"
for model in en-fa.tzf silero_vad.onnx; do
  gzip -dc "models/$model.gz" > "$out/models/$model.tmp"
  mv "$out/models/$model.tmp" "$out/models/$model"
done
if [ -f target/release/Nevisa.exe ]; then
  cp target/release/Nevisa.exe "$out/"
else
  cp target/release/Nevisa "$out/"
fi
```

پوشهٔ `dist/Nevisa` را با مدل‌هایش منتقل کنید. برای ساخت نصب‌کنندهٔ اختیاری ویندوز با Inno Setup دستور `ISCC.exe packaging/windows.iss` را اجرا کنید.

### بستهٔ اختیاری دبیان

```sh
set -e
pkg=$(mktemp -d)
chmod 755 "$pkg"
mkdir -p "$pkg/DEBIAN" "$pkg/usr/lib/nevisa" "$pkg/usr/bin" "$pkg/usr/share/doc/nevisa"
cp -R dist/Nevisa/Nevisa dist/Nevisa/models "$pkg/usr/lib/nevisa/"
ln -s ../lib/nevisa/Nevisa "$pkg/usr/bin/nevisa"
install -Dm644 packaging/nevisa.desktop "$pkg/usr/share/applications/nevisa.desktop"
cp -R README.md README.fa.md dist/Nevisa/assets "$pkg/usr/share/doc/nevisa/"
cp LICENSE "$pkg/usr/share/doc/nevisa/copyright"
arch=$(dpkg --print-architecture)
sed "s/@ARCH@/$arch/" packaging/debian.control > "$pkg/DEBIAN/control"
dpkg-deb --root-owner-group --build "$pkg" "dist/nevisa_0.1.0_$arch.deb"
rm -r -- "$pkg"
```

### بستهٔ مک با امضای محلی

```sh
set -e
app=dist/Nevisa/Nevisa.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp packaging/Info.plist "$app/Contents/"
mv dist/Nevisa/Nevisa "$app/Contents/MacOS/"
mkdir -p "$app/Contents/Resources/models"
mv dist/Nevisa/models/* "$app/Contents/Resources/models/"
rmdir dist/Nevisa/models
codesign --force --sign - "$app"
codesign --verify --strict "$app"
```

با ارسال برچسبی مانند `v0.1.2`، ساخت نسخه‌های ویندوز، لینوکس و مک آغاز می‌شود. پس از موفقیت هر سه، چهار بسته، یادداشت انتشار و فایل `SHA256SUMS.txt` در [صفحهٔ انتشارها](https://github.com/mrebrahimi16/nevisa/releases) منتشر می‌شوند. برچسب‌هایی مانند `v0.2.0-beta.1` و `v0.2.0-rc.1` پیش‌انتشار ایجاد می‌کنند. سایر برچسب‌ها فقط خروجی ساخت دارند. ارسال شاخه به‌تنهایی گردش کار را اجرا نمی‌کند.

## منبع و مجوز

مجوز Nevisa و TinyASR از نوع GPL-3.0-or-later است. [متن مجوز](LICENSE) را ببینید. کد TinyASR و مدل‌ها از نسخهٔ `e034289132667fa8e87dd8d474a4dc59d447b2dc` گرفته شده‌اند. اطلاعات مدل‌ها، داده‌های آموزشی و [Silero VAD](https://github.com/snakers4/silero-vad) در [راهنمای TinyASR](https://github.com/dkaraush/tinyasr/blob/e034289132667fa8e87dd8d474a4dc59d447b2dc/README.md) آمده است. هنگام توزیع برنامه، الزامات مجوز و ارائهٔ کد منبع را رعایت کنید.
