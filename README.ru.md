# SupBoost для Linux

Нативный Linux-порт [SupBoost / SteamHourBooster](https://github.com/supreaxd/SteamHourBooster).
Интерфейс остаётся на egui/eframe, а платформенный слой Windows заменён
решениями freedesktop/Linux.

Windows-версия по-прежнему развивается в исходном проекте и этим репозиторием
не затрагивается.

## Возможности

- Мультиаккаунтный буст Steam, расписания, ротация игр, динамические заголовки,
  переподключение и вход через Steam Guard.
- Инвентарь, My Listings, выпадение карточек, умная автопродажа, правила
  обмена и автоцены по живым данным Steam Community Market.
- Состояние аккаунтов, живые логи (экспорт CSV/TXT), резервное копирование и
  импорт/экспорт конфигурации, CSV-выгрузки.
- Значок в системном трее StatusNotifierItem, сворачивание в трей, поверх всех
  окон, компактный режим и собственная строка заголовка.
- Ночной режим низкой производительности через `powerprofilesctl`.
- Блокировка сна во время буста через `systemd-inhibit`.
- Уведомления рабочего стола через `notify-send`.
- Автозапуск XDG (`~/.config/autostart/supbooster.desktop`).
- Шифрование учётных данных ChaCha20-Poly1305. Случайный ключ хранится в
  `~/.config/SupBoost/secret.key` с правами `0600`.
- **Подключение к телефону (v1.5.3):** подключение к приложению SupBoost
  Android и управление им с ПК. Сопряжение один раз по шестизначному коду;
  соединение защищено TLS 1.2+ и закреплением SHA-256 сертификата.
- **Подключение к ПК (v1.5.3):** необязательный TLS-сервер, чтобы приложение
  Android управляло этим ПК (состояние, аккаунты, настройки, логи, действия).
  По умолчанию выключен; включается в **Настройки -> Подключение к ПК**.

## Требования

- Linux x86_64, X11 или Wayland.
- Rust stable и Cargo (<https://rustup.rs>).
- Зависимости сборки:

  **Debian / Ubuntu**
  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev \
    libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev
  ```

  **Fedora**
  ```bash
  sudo dnf install gcc gcc-c++ make pkgconf-pkg-config \
    libxkbcommon-devel libxkbcommon-x11 wayland-devel libX11-devel \
    libXcursor-devel libXrandr-devel libXi-devel mesa-libGL-devel
  ```

  **Arch Linux**
  ```bash
  sudo pacman -S base-devel pkgconf libxkbcommon libxkbcommon-x11 wayland \
    libx11 libxcursor libxrandr libxi mesa
  ```

- Необязательные программы: `zenity`/`kdialog`, `notify-send`,
  `powerprofilesctl`, `systemd-inhibit`.

## Сборка и запуск

```bash
cargo build --release
./target/release/supbooster
```

Для разработки:

```bash
cargo run
cargo test
```

## Установка

```bash
./packaging/install.sh
```

Скрипт собирает release-бинарник, если его нет, и устанавливает программу в
домашний каталог:

| Компонент | Путь |
| --- | --- |
| Бинарник | `~/.local/bin/supbooster` |
| Ярлык | `~/.local/share/applications/supbooster.desktop` |
| Иконка | `~/.local/share/icons/hicolor/256x256/apps/supbooster.png` |

Убедитесь, что `~/.local/bin` есть в `PATH`.

Переносимый архив:

```bash
./packaging/build-release.sh
# -> supbooster-linux-x86_64.tar.gz + .sha256
```

### Пакет Debian / Ubuntu (.deb)

```bash
./packaging/build-deb.sh
# -> dist/supbooster_1.5.3_amd64.deb
sudo apt install ./dist/supbooster_1.5.3_amd64.deb
```

Каждый релиз GitHub содержит архив исходников, переносимый архив и пакет `.deb`.

Удаление:

```bash
./packaging/install.sh --uninstall
```

## Системный трей

Трей работает через StatusNotifierItem по D-Bus (`ksni`). В KDE Plasma он
работает из коробки. В GNOME установите расширение *AppIndicator and
KStatusNotifierItem Support*. Если SNI-хоста нет, окно остаётся в панели задач,
а «свернуть в трей» заменяется обычным сворачиванием.

## Расположение данных

| Данные | Путь |
| --- | --- |
| Конфигурация | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/booster_config.json` |
| Ключ | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/secret.key` (`0600`) |
| Логи | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/logs/` |
| Кэши | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/` |
| Автозапуск | `${XDG_CONFIG_HOME:-~/.config}/autostart/supbooster.desktop` |

Конфигурация Windows и учётные данные, зашифрованные DPAPI, в Linux не
подходят. Добавьте аккаунты заново.

## Соответствие Windows → Linux

| Windows | Linux |
| --- | --- |
| DPAPI | ChaCha20-Poly1305 и ключ с правами `0600` |
| Реестр / Планировщик заданий | запись XDG autostart |
| План `powercfg` | `powerprofilesctl set power-saver` с восстановлением |
| `SetThreadExecutionState` | `systemd-inhibit --mode=block sleep infinity` |
| `Shell_NotifyIcon` | `ksni` StatusNotifierItem |
| `IFileDialog` | `zenity` / `kdialog` |
| MessageBox | `notify-send` |
| DWM / HyperGlass | сплошная тематическая поверхность |
| Обновление `.exe` | отключено; `packaging/install.sh` или пакеты |

## Примечания

- Размытие HyperGlass композитором доступно только в Windows; в Linux
  сохраняются настройки оттенка и контраста, но поверхность сплошная.
- Встроенное автообновление отключено.
- Wayland не даёт глобальных горячих клавиш приложению вне фокуса.
- Автоматизация Steam может нарушать соглашение подписчика Steam.
  Используйте на свой риск. Проект не связан с Valve Corporation.

## Лицензия

MIT. См. [LICENSE](LICENSE).
