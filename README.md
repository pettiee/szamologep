# Számológép

Gombos, ablakos számológép Macre, Rust nyelven (egui).

## Letöltés

**[Számológép letöltése (Apple Silicon Mac)](https://github.com/pettiee/szamologep/releases/latest/download/Szamologep-mac.zip)**

1. Töltsd le, majd dupla kattintással csomagold ki.
2. Húzd a **Számológép.app**-ot az **Alkalmazások** mappába.
3. Első indításkor a macOS figyelmeztet, hogy nem tudja ellenőrizni a fejlesztőt.
   Ilyenkor kattints a **Kész** gombra, majd nyisd meg a
   **Rendszerbeállítások → Adatvédelem és biztonság** oldalt, görgess le, és kattints a
   **Megnyitás mindenképp** gombra. Ezt csak egyszer kell megcsinálni.

   Másik megoldás: a Terminálban futtasd ezt, utána rendesen elindul:
   ```
   xattr -dr com.apple.quarantine /Applications/Számológép.app
   ```

## Használat

Egérrel a gombokra kattintva, vagy a billentyűzettel:

| Billentyű | Jelentés |
|---|---|
| `0–9`, `.` | számok, tizedespont (az ezreseket a kijelző vesszővel tagolja, pl. 1,234.5) |
| `+ - * /` | alapműveletek |
| `^`, `%` | hatványozás, maradék |
| `( )` | zárójelek |
| `p` | π |
| `g` | gyökvonás (√) |
| Enter vagy `=` | eredmény |
| Backspace | utolsó jel törlése |
| Esc | minden törlése |
| Cmd + C | a kijelző tartalmának másolása |

## Hogyan készül?

Minden feltöltés után a GitHub Actions egy Apple Silicon Macen lefordítja a programot
(`.github/workflows/mac-forditas.yml`), és a kész appot közzéteszi a
[Releases](https://github.com/pettiee/szamologep/releases) oldalon.

Saját gépen is lefordítható, ha telepítve van a Rust:
```
sh app-keszites.sh
```
