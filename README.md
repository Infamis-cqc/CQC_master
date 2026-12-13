# CQC_master

Prosta gra 2D typu stealth napisana w języku **Rust**, inspirowana serią *Metal Gear Solid* oraz stylistyką klasycznego Soliton Radaru. Projekt realizowany w ramach laboratoriów z programowania.

## Założenia projektu
Wcielasz się w agenta infiltrującego strzeżony obiekt. Twoim celem jest dotarcie do punktu ewakuacji (`EXIT`) bez wszczynania alarmu – wykorzystując skradanie oraz techniki walki wręcz (CQC).

### Planowane funkcjonalności (MVP)
- [x] Okno 2D i mapa na siatce stylizowana na Soliton Radar.
- [x] Płynne poruszanie się gracza (WASD / strzałki) z detekcją kolizji i punktem ewakuacji.
- [x] Strażnicy patrolujący wyznaczone trasy wraz ze stożkami widzenia (raycasting).
- [x] System alarmów (`Patrol` -> `Suspicious ?` -> `Alert !`) oraz wykrywanie hałasu przy biegu.
- [x] Mechanika CQC po podejściu do przeciwnika (rzut `Slam`, ciche obezwładnienie `Choke`) oraz wabik (`E`).
- [x] Wiele poziomów (3 sektory).

## Sterowanie
* **WASD / Strzałki** – ruch agenta
* **Shift** – bieg (szybszy ruch, ale generuje hałas słyszany przez strażników)
* **Spacja** – chwyt CQC po podejściu do strażnika (`1` Slam / `2` Choke)
* **E** – pukanie (wabik przyciągający pobliskich strażników)
* **Enter** – przejście do kolejnego sektora
* **R** – restart poziomu
* **ESC** – wyjście z gry

## Technologie
* **Rust** (edition 2021)
* **Macroquad** – renderowanie 2D, pętla gry i obsługa wejścia

## Uruchomienie
```bash
git clone https://github.com/Infamis-cqc/CQC_master.git
cd CQC_master
cargo run