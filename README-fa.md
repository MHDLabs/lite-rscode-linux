# Lite RSCode

<div dir="rtl">

[English](README.md)

Lite RSCode یک ویرایشگر دسکتاپ سبک و حریم‌خصوصی‌محور، شبیه VS Code، برای **Arch Linux x86_64** است که توسط [MHDLabs](https://github.com/MHDLabs) نگهداری می‌شود. این پروژه بر پایهٔ [RSCode](https://github.com/rokartur/rscode) ساخته شده است (پورت نیتیو Rust/GPUI از VS Code) و بخش‌های اصلی یک ویرایشگر واقعی را نگه می‌دارد: Explorer، ویرایش چندتبی با Syntax Highlighting، جستجو در فایل‌ها، ترمینال یکپارچه، Source Control، تنظیمات و میانبرهای صفحه‌کلید، Themeها، Workspaceها و Extension Host سازگار با VS Code با افزونه‌های [Open VSX](https://open-vsx.org).

تفاوت‌های اصلی، به‌صورت آگاهانه:

- **رندر فقط با OpenGL/OpenGL ES.** رندرر لینوکس به‌اجبار از GL backend در wgpu روی EGL استفاده می‌کند. هیچ مسیر کد، Fallback یا وابستگی Vulkan وجود ندارد. ببینید: [docs/GRAPHICS.md](docs/GRAPHICS.md).
- **بدون Telemetry برنامه.** هیچ گزارش استفاده، Analytics، آپلود Crash، شناسهٔ ردیابی یا سرویس حساب/احراز هویت Microsoft وجود ندارد. ببینید: [docs/PRIVACY.md](docs/PRIVACY.md).
- **رابط کاربری فقط انگلیسی.** منوها، فرمان‌ها، دیالوگ‌ها و تنظیمات انگلیسی‌اند. پشتیبانی از زبان‌های برنامه‌نویسی تحت تأثیر قرار نمی‌گیرد. ببینید: [docs/EXTENSIONS.md](docs/EXTENSIONS.md).
- **مجموعهٔ کوچک افزونه‌های داخلی.** Git، Markdown، JSON/JSONC، JavaScript/TypeScript، HTML/CSS/Emmet و Theme/Iconهای ضروری به‌صورت پیش‌فرض هستند؛ بقیه از Open VSX نصب می‌شوند.
- **بسته‌بندی Arch.** یک `PKGBUILD` نیتیو، بستهٔ `lite-rscode-<version>-<release>-x86_64.pkg.tar.zst` می‌سازد. به‌روزرسانی‌ها بسته‌های Arch هستند و با `pacman` نصب می‌شوند؛ Self-Updater، AppImage یا بیلد پلتفرم دیگری وجود ندارد.

## نصب

بسته را از [MHDLabs GitHub Releases](https://github.com/MHDLabs/lite-rscode-linux/releases) دانلود و با pacman نصب کنید:

</div>

```sh
sudo pacman -U lite-rscode-*-x86_64.pkg.tar.zst
lite-rscode
```

<div dir="rtl">

داده‌های کاربر در `~/.lite-rscode` قرار می‌گیرد. Desktop Entry برابر `com.mhdlabs.lite-rscode` و URL Protocol برابر `lite-rscode://` است.

## ساخت از سورس

ببینید: [docs/BUILD-ARCH.md](docs/BUILD-ARCH.md). به‌طور خلاصه: VS Code 1.150.0 را در `upstream/` کلون کنید، با pnpm نصب و کامپایل کنید، Extension Host را بسازید، سپس برنامهٔ Rust را بیلد و درخت بسته را آماده کنید.

## مجوز

Lite RSCode بر پایهٔ RSCode و VS Code است؛ برای Attribution و شرایط مجوز ببینید: [LICENSE.txt](LICENSE.txt)، [NOTICE.txt](NOTICE.txt) و [docs/UPSTREAM.md](docs/UPSTREAM.md).

</div>
