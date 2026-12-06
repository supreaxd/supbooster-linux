# SupBoost for Linux v1.5.5 - Phone to PC transfer, working drop scan

> **EN** | [TR](#türkçe) | [RU](#русский)

## English

v1.5.5 brings the Linux port in line with Windows 1.5.5.

### Highlights

- **`accounts.import` (phone → PC):** a paired phone can push its accounts to
  this PC over the existing TLS + certificate-pinning + pairing channel. Steam
  **session tokens**, Guard secrets and game lists are adopted; accounts are
  matched by username, updated in place and started immediately. **Passwords
  are never transmitted.**
- **Use it from the phone:** **PC → Accounts → Export to PC** on Android
  **1.6.2** or newer. Requires the `full` remote scope; every import is written
  to the audit log.
- **Active drop scan fixed:** the badges page is now requested with the
  account's `steamLoginSecure` session, which Steam requires to render the
  "card drops remaining" counter. Previously the scan silently found 0 games.
- **Correct game names:** the parser matches the full `badge_title` class and
  collapses `&nbsp;`/tab runs, so drop rows show the real game name.
- **Packaging:** CI builds and publishes
  `supbooster-linux-x86_64.tar.gz` and
  `dist/supbooster_1.5.5_amd64.deb` (with `.sha256` files) for `v*` tags.

### Install

```bash
sudo apt install ./supbooster_1.5.5_amd64.deb
# or the portable tarball
tar -xzf supbooster-linux-x86_64.tar.gz
```

Existing accounts, tokens, pairings and settings are kept.

### Firewall

If the phone cannot connect over Wi-Fi, allow inbound TCP 8765:

```bash
sudo ufw allow 8765/tcp
```

## Türkçe

v1.5.5, Linux sürümünü Windows 1.5.5 ile aynı seviyeye getiriyor.

### Öne çıkanlar

- **`accounts.import` (telefon → PC):** eşleşmiş bir telefon, hesaplarını
  mevcut TLS + sertifika pinleme + eşleştirme kanalıyla bu PC'ye gönderebilir.
  Steam **oturum anahtarları**, Guard gizli anahtarları ve oyun listeleri alınır;
  hesaplar kullanıcı adına göre eşleşir, yerinde güncellenir ve hemen başlatılır.
  **Şifreler asla aktarılmaz.**
- **Telefondan kullanım:** Android **1.6.2** veya üzerinde
  **PC → Accounts → Export to PC**. `full` uzak kapsamı gerekir; her içe
  aktarma denetim kaydına yazılır.
- **Aktif drop taraması düzeltildi:** rozet sayfası artık hesabın
  `steamLoginSecure` oturumuyla isteniyor; Steam "kalan kart dropları"
  sayacını yalnızca bu şekilde gösteriyor. Önceki sürümde tarama sessizce
  0 oyun buluyordu.
- **Doğru oyun adları:** ayrıştırıcı `badge_title` sınıfının tamamını
  eşleştiriyor ve `&nbsp;`/sekme boşluklarını temizliyor.
- **Paketleme:** CI, `v*` etiketleri için
  `supbooster-linux-x86_64.tar.gz` ve
  `dist/supbooster_1.5.5_amd64.deb` (`.sha256` dosyalarıyla) üretip yayınlar.

### Kurulum

```bash
sudo apt install ./supbooster_1.5.5_amd64.deb
# veya taşınabilir arşiv
tar -xzf supbooster-linux-x86_64.tar.gz
```

Mevcut hesaplar, anahtarlar, eşleştirmeler ve ayarlar korunur.

### Güvenlik duvarı

Telefon Wi-Fi üzerinden bağlanamıyorsa 8765 numaralı TCP portuna izin verin:

```bash
sudo ufw allow 8765/tcp
```

## Русский

v1.5.5 приводит Linux-версию в соответствие с Windows 1.5.5.

### Главное

- **`accounts.import` (телефон → ПК):** сопряжённый телефон может отправлять
  аккаунты на этот ПК по существующему каналу TLS + pinning + сопряжение.
  Принимаются токены сессии Steam, секреты Guard и списки игр; аккаунты
  сопоставляются по имени пользователя, обновляются и сразу запускаются.
  **Пароли никогда не передаются.**
- **Использование с телефона:** **PC → Accounts → Export to PC** на Android
  **1.6.2** или новее. Требуется область `full`; каждый импорт пишется в
  журнал аудита.
- **Исправлено сканирование дропов:** страница бейджей запрашивается с
  сессией `steamLoginSecure` аккаунта — только так Steam показывает счётчик
  «осталось карточек». Раньше сканирование молча находило 0 игр.
- **Правильные названия игр:** парсер сопоставляет полный класс `badge_title`
  и убирает `&nbsp;`/табуляции.
- **Пакеты:** CI собирает и публикует `supbooster-linux-x86_64.tar.gz` и
  `dist/supbooster_1.5.5_amd64.deb` (с `.sha256`) для тегов `v*`.

### Установка

```bash
sudo apt install ./supbooster_1.5.5_amd64.deb
# или переносимый архив
tar -xzf supbooster-linux-x86_64.tar.gz
```

Аккаунты, токены, сопряжения и настройки сохраняются.

### Брандмауэр

Если телефон не подключается по Wi-Fi, разрешите входящий TCP 8765:

```bash
sudo ufw allow 8765/tcp
```
