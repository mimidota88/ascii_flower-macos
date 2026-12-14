# ASCII-сцены

3D-анимации из ASCII-символов в своём окне: цветок, котик на планетке,
огненный и ледяной кристаллы, бабочка. Работает на Windows и macOS.

```
launcher [--scene flower|cat|crystals|butterfly|random]
```

Без `--scene` показывается цветок. Пробел — заново, F — весь экран, Esc — выход.

## Сборка

- Windows: `cargo build --release`
- macOS: приложение «Цветок.app» собирает GitHub Actions (`.github/workflows/macos.yml`),
  готовый zip лежит в артефактах сборки.
