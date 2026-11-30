# CQC_master

Prosta gra terminalowa (TUI) napisana w języku **Rust**, inspirowana serią *Metal Gear Solid* oraz stylistyką klasycznego Soliton Radaru. Projekt realizowany w ramach laboratoriów z programowania.

## Założenia projektu
Wcielasz się w agenta infiltrującego strzeżony obiekt. Twoim celem jest dotarcie do punktu ewakuacji bez wszczynania alarmu – wykorzystując skradanie oraz techniki walki wręcz (CQC).

### Planowane funkcjonalności (MVP)
- [ ] Mapa na siatce 2D wyświetlana w terminalu (styl Soliton Radar).
- [ ] Poruszanie się gracza z detekcją kolizji.
- [ ] Strażnicy patrolujący wyznaczone trasy wraz ze stożkami widzenia.
- [ ] System alarmów (`Patrol` -> `Suspicious ?` -> `Alert !`).
- [ ] Mechanika CQC po podejściu do przeciwnika (rzut, ciche obezwładnienie).

## Technologie
* **Rust** (edition 2021)
* **Ratatui** & **Crossterm** *(planowane do renderowania interfejsu w terminalu)*

## Uruchomienie
```bash
git clone [https://github.com/Infamis-cqc/CQC_master.git](https://github.com/Infamis-cqc/CQC_master.git)
cd CQC_master
cargo run