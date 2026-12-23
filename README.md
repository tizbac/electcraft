# ElectCraft

**ElectCraft** è un programma in **Rust** per progettare impianti elettrici e quadri elettrici con schemi **unifilari** e **multifilari**, organizzati in **progetti multi-tavola** salvati nel formato aperto **`.ecsch`**. Nasce con le **librerie craft di StoryTold** (`storytold/craft-libs`: `craft-theme`, `craft-host`, fork egui/eframe, patch crate) e comprende un editor desktop, una versione web (WebAssembly), una CLI e un motore di calcolo per sezioni dei conduttori e corrente di corto circuito presunta.

![ElectCraft — schema unifilare](docs/screenshot.png)

## Funzionalità

- **Progetti multi-tavola**: ogni progetto contiene più schede (unifilare, multifilare, funzionale, planimetria, cabina MT/BT, fotovoltaico, legenda simboli, distinta componenti) con schede in alto per creare, duplicare, eliminare, riordinare e cambiare tavola. Tutte le tavole sono salvate in un unico file `.ecsch`.
- **Chiusura protetta**: se il progetto contiene modifiche non salvate, la chiusura della finestra (X / Alt+F4), il menu **File → Esci** e `Ctrl+Q` mostrano una richiesta di conferma con **Salva**, **Non salvare** e **Annulla**; sul web il browser chiede conferma prima di chiudere o ricaricare la scheda (`beforeunload`).
- **Formato `.ecsch` versionato** (JSON UTF-8, `format: "ecsch"`, `version: 1`): caricamento, salvataggio, salva con nome, validazione, compatibilità retroattiva e **id simbolo stabili e univoci** (aggiungere simboli non rompe i file esistenti). Specifica completa in [docs/formato_ecsch.md](docs/formato_ecsch.md).
- **Libreria di 313 simboli CEI** in 9 categorie: rete e distribuzione MT/BT, protezioni (magnetotermici 1P…4P, magnetotermici differenziali, differenziali puri, MCCB, ACB, fusibili, sezionatori, contattori, relè termici, SPD tipo 1/2/1+2/3/DC, rifasamento, UPS, generatore/ATS), fotovoltaico e accumulo (moduli, stringhe, quadro DC, fusibili gPV, sezionatori/interruttori DC, inverter mono/trifase/ibrido/batteria, batterie e BMS, M1/M2, SPI/DDI CEI 0-21, ottimizzatore), utilizzatori civili e industriali (lampade, prese 10/16 A, Schuko, bipasso, industriali 3P+T/3P+N+T/CEE, wallbox, motori, pompe, ventilatori, elettrodomestici, condizionatori), comandi civili (interruttore, bipolare, deviatore, invertitore, pulsanti, relè passo-passo, temporizzatore, crepuscolare, PIR, fotocellula, dimmer, citofono, termostato), impianti e strutture, rivelazione e sicurezza, automazione industriale (contatti, selettori, PLC, HMI, moduli I/O, bus di campo, PT100, trasduttori 4–20 mA, elettrovalvole, serrande, encoder) e terra/connessioni. Elenco completo in [docs/simboli.md](docs/simboli.md).
- **Disegno unifilare e multifilare**: una pagina multifilare disegna i poli dei dispositivi separati e i cavi multipolari come conduttori paralleli affiancati ed etichettati (L1/L2/L3/N/PE, DC+/DC−) con colori per ruolo.
- **Collegamento cavi con snap**: strumento Cavo con aggancio automatico a **pin dei simboli**, **estremità/waypoint dei cavi** e **griglia 5 mm**, anteprima live, indicatore di snap con nome del pin (`Q1 · top`), instradamento ortogonale con gomito automatico, waypoint intermedi (`Shift+clic`), chiusura con `Enter` o su pin, `Esc` per annullare. I cavi agganciati ai pin **seguono automaticamente** l'elemento quando viene spostato o ruotato. In Proprietà si cambiano tipo (AC, DC+, DC−, neutro, PE, comando, dati, terra, segnale), numero di conduttori 1–32, sezione, circuito e fasi.
- **Etichette indipendenti**: la descrizione di ogni componente (es. `C16 2P · Prese`) è posizionata **di lato** al simbolo per default (destra, poi sinistra/alto/basso evitando collisioni) e può essere **trascinata da sola** sulla tavola; l'offset è salvato nel `.ecsch` e si ripristina con *Ripristina auto* in Proprietà. Le tavole di esempio hanno spaziatura ampia (A2/A1) per etichette leggibili.
- **Tabella caratteristiche nel cartiglio (opzionale)**: ogni tavola può mostrare, subito sopra il cartiglio, la tabella per circuito in italiano con le 24 voci degli schemi unifilari (Sigla utenza, Descrizione, Potenza contemporanea [kW], Corrente (Ib) [A], CosFi, Coeff. di contemporaneità [%], Schema funzionale, Marca, Modello, Esecuzione, Tipologia, In/Im max/min/Reg. [A], P.d.I. / Curva [kA], Id/Classe [A], Polarità, Caduta di tensione percentuale [%], Voltmetro/Amperometro, Sigla cavo, Lunghezza [m], Posa, K correttivi, Sezione [mmq], Portata (Iz) [A]). I valori vengono letti dai campi tecnici dell'elemento (`Potenza`, `Ib`, `CosFi`, `Marca`, `Modello`, `In`, `Im`, `P.d.I.`, `Curva`, `Id / Classe`, `Polarità`, `Cavo`, `Lunghezza`, `Posa`, `K correttivi`, `Sezione`, `Portata (Iz)`, ...) oppure dedotti da etichetta, simbolo e cavi collegati. Si attiva da **Visualizza → Tabella caratteristiche nel cartiglio** o da Proprietà/Impostazioni tavola e si salva nel `.ecsch` (`show_characteristics`); cliccando una cella sulla tavola si modifica direttamente sul canvas (Invio conferma, Esc annulla) e il valore viene salvato nei `fields` dell'elemento.
- **Icone e tooltip**: menu a discesa con icone vettoriali, toolbar compatta con icone e **testo descrittivo come tooltip** (con scorciatoia), schede tavola con icone e tooltip, palette con anteprima e scheda informativa.
- **Esportazioni**: **SVG** (tavola), **PDF vettoriale multi-pagina** (tutte le tavole o una sola, font Type1 con encoding WinAnsi), **DXF R12** in millimetri con layer per ruolo/colore (tutte le tavole affiancate o una sola), **catalogo simboli SVG**.
- **Stampa**: menu File → Stampa… (`Ctrl+P`) con scelta fra tutto il progetto o la tavola corrente, copie, opzioni griglia/cartiglio/etichette. Sul desktop invia il PDF vettoriale alla stampante predefinita tramite `lp`/`lpr` (CUPS), con fallback all'apertura del PDF nel visualizzatore di sistema; sul web scarica il PDF pronto per la stampa del browser. Anche da CLI: `electcraft-cli print`.
- **Calcolo sezioni e corrente di corto presunta** (finestra *Calcolo* e CLI `calc`): corrente d'impiego, scelta di `In`, portata con fattori di temperatura e raggruppamento (IEC 60364-5-52), caduta di tensione (CEI 64-8 sez. 525), Icc presunta da trasformatore MT/BT o da Icc nota (IEC 60909), Icc trifase e fase-neutro minima, verifica potere di interruzione, soglia magnetica per curva B/C/D/K/Z, verifica adiabatica, sezione PE (CEI 64-8 / IEC 60364-5-54). Con un clic crea una tavola A4 con il report del calcolo.
- **Tavole generate**: **Legenda simboli** (raggruppata per categoria con anteprima, nome, id e riferimento CEI) e **Distinta componenti** (posizione, simbolo, descrizione, note, pagina).
- **Verifica progetto**: controlli strutturali (simboli sconosciuti, pin non validi, sigle duplicate sullo stesso simbolo, etichette vuote, protezioni senza caratteristiche, tavole vuote) e promemoria progettuali CEI (SPD DC/AC per inverter, differenziale tipo A/F/B, sezionamenti batteria, terra/equipotenziale, SPD, struttura quadri).
- **Esempi completi** multi-tavola in `examples/` (civile, industriale, fotovoltaico/accumulo, catalogo di tutti i simboli).
- **Tema chiaro/scuro** basato sui token di `craft-theme`, pannelli ridimensionabili, zoom/pan, griglia, scorciatoie da tastiera, accessibilità dei controlli con etichette e tooltip.

## Screenshot

| Unifilare appartamento (A2) | Multifilare luce commutata |
|---|---|
| ![Unifilare](docs/screenshots/unifilare.png) | ![Multifilare](docs/screenshots/multifilare.png) |
| **Cabina MT/BT e quadro industriale** | **Fotovoltaico con accumulo** |
| ![Industriale](docs/screenshots/industriale.png) | ![Fotovoltaico](docs/screenshots/fotovoltaico.png) |
| **Calcolo sezioni e corto circuito** | **Stampa** |
| ![Calcolo](docs/screenshots/calcolo.png) | ![Stampa](docs/screenshots/stampa.png) |
| **Quadro generale edificio universitario** | **Illuminazione KNX/DALI** |
| ![Università](docs/screenshots/universita.png) | ![KNX/DALI](docs/screenshots/universita_knx.png) |

**Tabella caratteristiche nel cartiglio** (valori per circuito in italiano, modificabili cliccando le celle sulla tavola):

![Tabella caratteristiche nel cartiglio](docs/screenshots/tabella_caratteristiche.png)

## Download e pacchetti di release

Ogni release GitHub pubblica (oltre al bundle web `electcraft-web-<ver>.zip`) i seguenti pacchetti, con `SHA256SUMS.txt`:

- **Windows**: installer `electcraft-<ver>-windows-x86_64-setup.exe` (installazione per utente, scorciatoie, associazione `.ecsch`, disinstallatore) e versione portable `electcraft-<ver>-windows-x86_64-portable.zip`.
- **Linux**: pacchetti `electcraft_<ver>_amd64.deb`, `electcraft-<ver>-1.x86_64.rpm` e archivio portable `electcraft-<ver>-linux-x86_64-portable.tar.gz`. Includono GUI `electcraft`, CLI `electcraft-cli`, voce di menu `.desktop`, icona ed esempi.
- **Web**: `electcraft-web-<ver>.zip`.

I pacchetti vengono generati dalla workflow GitHub Actions `.github/workflows/release.yml` su tag `v*` (e testabili con `workflow_dispatch`). In locale: `scripts/package-linux.sh` e `scripts/package-windows.ps1`.

## Compilazione ed esecuzione

Requisiti: **Rust ≥ 1.95** (edizione 2024), Linux con X11/Wayland (desktop). Le dipendenze StoryTold craft sono prese da GitHub (`https://github.com/storytold/craft-libs`) con revisione fissata `4be7bed28a06e3b2725c44e2ba59058a7bb6044c`; restano le `[patch.crates-io]` per i fork `storytold/egui` e `storytold/winit` e per `skrifa` (vendorizzato in `craft-libs`). Il `Cargo.lock` è committato per build riproducibili.

```bash
# Editor desktop
cargo build --release -p electcraft
./target/release/electcraft                       # apre l'esempio civile
./target/release/electcraft examples/industriale_quadro.ecsch
./target/release/electcraft --sample fotovoltaico

# CLI
cargo build --release -p electcraft-cli
./target/release/electcraft-cli --help
```

### Web (WebAssembly)

```bash
rustup target add wasm32-unknown-unknown
./web/build-wasm.sh
python3 -m http.server --directory target/web 8080
# aprire http://localhost:8080
```

La versione web carica l'esempio civile all'avvio, permette di aprire/salvare `.ecsch` tramite download, esportare SVG/PDF/DXF e stampare scaricando il PDF.

## Formato `.ecsch`

Vedi la specifica completa in [docs/formato_ecsch.md](docs/formato_ecsch.md). In sintesi:

```json
{
  "format": "ecsch",
  "version": 1,
  "generator": "ElectCraft 0.2.0",
  "project": {
    "title": "Impianto elettrico appartamento",
    "pages": [
      {
        "id": 1, "title": "Unifilare appartamento", "kind": "unifilare",
        "paper": "a2", "landscape": true,
        "elements": [
          { "id": 12, "symbol": "mtd_2p", "x": 162, "y": 255,
            "rotation": 0, "scale_x": 1, "scale_y": 1, "tag": "Q2",
            "label": "C16 2P 30mA · Prese", "label_offset": null,
            "fields": { "In": "16 A", "tipo": "A" } }
        ],
        "wires": [
          { "id": 44, "from": { "type": "pin", "element": 12, "pin": 0 },
            "to": { "type": "pin", "element": 13, "pin": 0 },
            "waypoints": [[162, 290]], "kind": "ac", "conductors": 3,
            "sections": "3G2.5", "label": "Luci", "phases": [] }
        ],
        "texts": []
      }
    ]
  }
}
```

I simboli sono referenziati da **id stringa stabili** (`magnetotermico_2p`, `mtd_4p`, `differenziale_2p`, `spd_tipo2`, `spd_dc`, `modulo_fotovoltaico`, `inverter_ibrido`, `batteria`, `banco_batterie`, `plc`, `dispositivo_generale`, …). Il caricamento rifiuta formato/versione errati, simboli sconosciuti, pin fuori intervallo, pagine vuote o id duplicati.

## Esempi inclusi

| File | Tavole | Contenuto |
|---|---|---|
| `examples/civile_appartamento.ecsch` | 4 | Unifilare A2 appartamento (10 linee, DG MTD 32 A 30 mA tipo A, sbarra, SPD tipo 2, dispersore); multifilare luce commutata a 3 punti (interruttore, deviatore, invertitore, deviatore) + presa L/N/PE; legenda; distinta. |
| `examples/industriale_quadro.ecsch` | 6 | Cabina MT/BT 20/0,4 kV 630 kVA uk 6% con sezionatore/interruttore MT, TA/TV, ACB 2000 A, 10 partenze (A1); multifilare avvio diretto motore con comando 230 V e autoritenuta; multifilare inversione di marcia con interblocco elettrico; schema funzionale PLC/HMI/modulo I/O e strumentazione di campo; legenda; distinta. |
| `examples/fotovoltaico_accumulo.ecsch` | 5 | FV residenziale 4 kWp con inverter ibrido 6 kW, accumulo LFP 10 kWh, SPD DC/AC, MTD tipo B, SPI/DDI CEI 0-21, M2/M1, DG; retrofit AC-coupled con inverter batteria separato; FV trifase 100 kW con cabina MT/BT 0,4/20 kV; legenda; distinta. |
| `examples/universita_quadro.ecsch` | 4 | Esempio ispirato a un edificio universitario: quadro generale BT con partenza fornitura, contatore ente, QG0, misure (V, A con TA, Hz con TA, multimetro), SPD tipo 1+2, sgancio di emergenza (fusibile + bobina + pulsante fungo), partenze illuminazione/FM/UTA/ascensore/presa/UPS, gruppo elettrogeno con interblocco meccanico e chiave, **tabella caratteristiche compilata nel cartiglio** (9 utenze: QG0, F0, Q1…Q6, F1); quadro illuminazione KNX/DALI con alimentatore, accoppiatore, gateway KNX/DALI, attuatore, interruttore orario e crepuscolare; legenda; distinta. |
| `examples/catalogo_simboli.ecsch` | 12 | Tutti i 313 simboli ordinati per categoria, con id stabile e nome. |

Rigenerare gli esempi: `electcraft-cli examples --out examples`.
Altri esempi unifilari CEI 0-21 e CEI 0-16 sono disponibili nelle fonti citate in [docs/ricerca_CEI.md](docs/ricerca_CEI.md).

## Uso dell'editor

- **Palette simboli** (sinistra): ricerca testuale, filtro per categoria, anteprime; clic su un simbolo e poi sulla tavola per inserirlo (`R` ruota il simbolo in inserimento, `Esc` annulla, `Shift` mantiene lo strumento attivo).
- **Seleziona** (`V`): clic su simbolo, cavo, testo o etichetta; **Ctrl+clic** aggiunge/toglie elementi dalla selezione; **trascina sul vuoto** per disegnare un rettangolo di selezione (Ctrl+trascina aggiunge alla selezione esistente); trascina uno degli elementi selezionati per spostare **tutto il gruppo** mantenendo le distanze (snap 5 mm e guide di allineamento; i cavi collegati ai pin seguono automaticamente); trascina un'**etichetta** per spostarla indipendentemente; frecce per spostare di 1 mm (Shift 5 mm). Con più elementi selezionati, Proprietà mostra l'elenco e i pulsanti Duplica / Ruota 90° / Elimina; funzionano anche Copia/Incolla e Canc su tutta la selezione. In Proprietà (selezione singola): sigla, descrizione, note, rotazione, posizione, scala, dati tecnici (mappa campo/valore), duplica/elimina, ripristino posizione etichetta.
- **Tabella caratteristiche**: in Proprietà tavola (o menu Visualizza) si attiva *Tabella caratteristiche nel cartiglio*; le celle si modificano direttamente sulla tavola con un clic (Invio conferma, Esc annulla). Da Proprietà elemento, sezione *Caratteristiche circuito (cartiglio)*, si compilano gli stessi campi con etichette in italiano; i valori mancanti sono indicati con `---`, mentre Schema funzionale e Voltmetro/Amperometro restano vuoti se non compilati.
- **Cavo** (`W`): primo clic su pin/punto, secondo clic per chiudere; `Shift+clic` aggiunge waypoint, `Enter` termina sull'ultimo waypoint, `Esc` annulla. Snap a pin (con nome), estremità cavi e griglia; instradamento ortogonale attivo/disattivo (`O`).
- **Testo** (`T`): clic per inserire una nota, poi modifica testo/dimensione/grassetto/posizione in Proprietà.
- **Zoom/Pan**: rotella del mouse (zoom sul puntatore), tasto centrale o `Spazio+trascina` per pan, `F`/`Home`/`Ctrl+0` per adattare la tavola.
- **Tavole**: schede in alto; pulsanti icona per nuova tavola, duplica, elimina, sposta; tipo/formato/orientamento in Proprietà o Impostazioni tavola. Legenda e distinta si generano dal menu Tavola o si aggiornano automaticamente perché calcolate al rendering.
- **Verifica**: toolbar o menu Tavola/Strumenti; la finestra elenca errori, avvisi e note con collegamento alla tavola.
- **Calcolo**: toolbar o menu Strumenti; risultati aggiornati in tempo reale, copia negli appunti, crea una nuova tavola A4 con il report.
- **Stampa**: `Ctrl+P` o menu File.

### Scorciatoie principali

| Tasto | Azione |
|---|---|
| `Ctrl+N` / `Ctrl+O` | Nuovo progetto / Apri `.ecsch` |
| `Ctrl+S` / `Ctrl+Shift+S` | Salva / Salva con nome |
| `Ctrl+P` | Stampa |
| `Ctrl+Z` / `Ctrl+Y` / `Ctrl+Shift+Z` | Annulla / Ripeti |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+D` | Copia / Incolla / Duplica elemento |
| `Canc` / `Backspace` | Elimina selezione |
| `V` / `W` / `T` | Seleziona / Cavo / Testo |
| `Ctrl+clic` | Aggiunge o toglie un elemento dalla selezione |
| Trascina sul vuoto | Selezione rettangolare di più elementi (Ctrl+trascina: aggiunge) |
| `R` | Ruota di 90° elementi selezionati o simbolo in inserimento |
| `Shift+clic` (cavo) | Aggiunge un waypoint |
| `Enter` / `Esc` | Termina il cavo / annulla o torna a Seleziona |
| Frecce (Shift) | Sposta elemento di 1 mm (5 mm) |
| Rotella / tasto centrale / `Spazio+trascina` | Zoom / pan |
| `F` / `Home` / `Ctrl+0` | Adatta tavola alla finestra |
| `+` / `−` | Zoom avanti / indietro |
| `G` / `S` / `O` | Griglia / Snap / Ortho |
| `PagSu` / `PagGiù` | Tavola precedente / successiva |
| `F1` | Finestra scorciatoie |

## Ricerca sulle norme CEI

La ricerca su come si costruiscono gli schemi unifilari e multifilari a norma CEI e la mappatura dei simboli è documentata in [docs/ricerca_CEI.md](docs/ricerca_CEI.md). Copre: differenze unifilare/multifilare, norme CEI 3-14/15/16/18/19/20/23/25/33/35-42, CEI 64-8, CEI 0-16, CEI 0-21, CEI 82-25, IEC 60364-5-52, IEC 60909, IEC 60364-7-712, IEC TS 62548, IEC 61643, criteri per fotovoltaico/accumulo/SPD/differenziali, formule e assunzioni di calcolo, fonti web consultate.

> **Avvertenza**: ElectCraft è uno strumento di progettazione e supporto didattico. Schemi, esempi e calcoli non sostituiscono la relazione di calcolo, le verifiche normative complete e la firma di un professionista abilitato.

## CLI

```bash
electcraft-cli inspect examples/civile_appartamento.ecsch
electcraft-cli validate examples/industriale_quadro.ecsch
electcraft-cli new -o nuovo.ecsch --sample civile
electcraft-cli examples --out examples
electcraft-cli export-svg examples/civile_appartamento.ecsch --page 1 -o tavola1.svg
electcraft-cli export-svg examples/industriale_quadro.ecsch --all -o export_svg/
electcraft-cli export-pdf examples/industriale_quadro.ecsch -o industriale.pdf
electcraft-cli export-dxf examples/fotovoltaico_accumulo.ecsch -o fv.dxf
electcraft-cli export-library -o catalogo_simboli.svg
electcraft-cli symbols --filter differenziale
electcraft-cli symbols --json > simboli.json
electcraft-cli print examples/civile_appartamento.ecsch --dry-run
electcraft-cli print examples/civile_appartamento.ecsch --copies 2
electcraft-cli calc --system mono --power-kw 1.5 --cos-phi 0.9 --efficiency 1 \
  --load-type lighting --length-m 15 --method b1 --icu-ka 6 --source icc --icc-ka 6
electcraft-cli calc --system trifase --power-kw 18.5 --cos-phi 0.86 --efficiency 0.92 \
  --load-type motor --length-m 60 --method e --icu-ka 25 --json
```

## Architettura

```text
crates/core/     electcraft-core: modello dati, libreria simboli (313 id stabili), rendering
                 vettoriale condiviso, .ecsch, export SVG/PDF/DXF, calcoli, validazione, esempi
crates/ui/       electcraft-ui: editor egui/eframe condiviso desktop/web, canvas, palette,
                 proprietà, dialoghi, icone vettoriali, tema craft-theme
crates/cli/      electcraft-cli: inspect, validate, new, examples, export-*, symbols, print, calc
apps/electcraft/     app desktop (eframe + wgpu, rfd, stampa lp/lpr)
apps/electcraft-web/ app WebAssembly (eframe web, download/upload, stampa via PDF)
examples/        progetti .ecsch pronti
docs/            ricerca CEI, formato .ecsch, catalogo simboli, screenshot
web/             build-wasm.sh e pagina HTML
```

### Librerie StoryTold craft

Il workspace usa le librerie craft di StoryTold (`https://github.com/storytold/craft-libs`) con revisione fissata `4be7bed28a06e3b2725c44e2ba59058a7bb6044c` in `Cargo.toml`:

- `craft-theme` — token semantici del design system (tema Adwaita chiaro/scuro) mappati su egui;
- `craft-host` (feature `ui`) — host dell'applicazione installato sul contesto egui (`Host::builder(AppInfo { id: "electcraft", ... })`);
- `egui`/`eframe` dal fork StoryTold con le patch `[patch.crates-io]` richieste da craft-libs (`storytold/egui`, `storytold/winit`, `skrifa`).

L'interfaccia usa le API `eframe::App::logic` / `ui`, lo stile e i colori dei token craft, con icone vettoriali disegnate in `crates/ui/src/icons.rs` (nessun asset binario esterno).

### Renderer unico

`electcraft-core::render` produce primitive vettoriali in millimetri con ruoli colore semantici (ink, muted, grid, frame, neutral, PE, DC+, DC−, control, data, accent). Lo stesso albero alimenta canvas egui, SVG, PDF e DXF: ciò che si vede nell'editor è ciò che si esporta e si stampa. Le etichette sono posizionate in `element_label_layouts` (lato destro, sinistro, alto, basso con controllo collisioni su simboli, etichette, cornice e cartiglio; offset manuale se presente).

## Test e verifiche

```bash
cargo test -p electcraft-core          # 21 test di integrazione
cargo test --workspace
cargo build --release -p electcraft -p electcraft-cli -p electcraft-web
cargo check --target wasm32-unknown-unknown -p electcraft-web
./web/build-wasm.sh
```

I test core coprono: unicità/stabilità degli id simbolo e copertura delle categorie; disegno finito di tutti i 313 simboli in modo unifilare e multifilare; round-trip `.ecsch` (multi-tavola, pin, waypoint, etichette manuali); rifiuto di formato/versione/simboli sconosciuti; trascinamento logico degli estremi pin quando l'elemento si muove/ruota; duplicazione tavola con rimappatura dei pin; validazione dei 5 esempi e del catalogo; etichette di lato senza sovrapposizioni; tabella caratteristiche (24 righe, valori derivati e layout sopra il cartiglio); struttura SVG/PDF multi-pagina/DXF; conversioni e calcoli elettrici (trasformatore, cavo, Icc trifase/fase-neutro, portata, fattori di correzione, caduta di tensione, PE, soglia magnetica, adiabatica).

## Licenza

**GPL-3.0-or-later** — GNU General Public License v3.0 (o versione successiva). Testo completo in [`LICENSE`](LICENSE).
