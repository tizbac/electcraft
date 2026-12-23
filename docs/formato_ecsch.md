# Formato progetto ElectCraft `.ecsch`

`.ecsch` è il formato nativo di ElectCraft: un documento **JSON UTF-8 versionato** che contiene l'intero progetto multi-tavola (metadati, tavole, simboli, cavi, etichette, note). È leggibile, diffabile, indipendente dall'interfaccia e sicuro da riaprire dopo l'aggiunta di nuovi simboli.

Estensione: `.ecsch` · MIME: `application/x-electcraft-ecsch+json` · tipo file: `ecsch` · versione corrente: `1`.

## Involucro del file

```json
{
  "format": "ecsch",
  "version": 1,
  "generator": "ElectCraft 0.2.0",
  "project": {
    "title": "Impianto elettrico appartamento",
    "client": "Famiglia Rossi",
    "designer": "Studio Tecnico",
    "location": "Via Roma 12, Milano",
    "date": "2026-12-23",
    "revision": "A",
    "description": "...",
    "notes": "",
    "next_id": 120,
    "pages": [ ... ]
  }
}
```

| Campo | Tipo | Descrizione |
|---|---|---|
| `format` | string | Sempre `"ecsch"`. Un formato diverso viene rifiutato. |
| `version` | intero | Versione del formato; ElectCraft rifiuta versioni sconosciute o superiori a quella supportata. |
| `generator` | string | Applicazione che ha scritto il file (informativo). |
| `project` | oggetto | Documento vero e proprio. |

Tutti gli oggetti hanno `#[serde(default)]`: i campi mancanti (per esempio in file creati da versioni precedenti) assumono il valore predefinito. I campi opzionali aggiunti in futuro (`label_offset`, ecc.) non rompono i file vecchi.

## Progetto

| Campo | Default | Descrizione |
|---|---|---|
| `title` | `"Nuovo progetto elettrico"` | Titolo mostrato nel cartiglio. |
| `client`, `designer`, `location` | `""` | Dati del cartiglio. |
| `date` | `""` | Data testuale (es. `2026-12-23`). |
| `revision` | `"A"` | Revisione di progetto. |
| `description`, `notes` | `""` | Descrizione e note generali. |
| `next_id` | `1` | Contatore identificativi; al caricamento viene comunque ricalcolato (`reindex_ids`). |
| `pages` | una tavola A3 | Elenco ordinato delle tavole (almeno una). |

## Tavola (`pages[]`)

```json
{
  "id": 1,
  "title": "Unifilare appartamento",
  "kind": "unifilare",
  "paper": "a2",
  "landscape": true,
  "revision": "A",
  "description": "Distribuzione da contatore M1 ...",
  "show_characteristics": false,
  "elements": [],
  "wires": [],
  "texts": []
}
```

- `kind`: `unifilare`, `multifilare`, `funzionale`, `planimetria`, `cabina_mt_bt`, `fotovoltaico`, `legenda`, `distinta`.
  - `multifilare` attiva il modo **multifilare** (poli e conduttori separati); gli altri tipi disegnano in modo unifilare. `legenda` e `distinta` sono tavole generate automaticamente dal progetto.
- `paper`: `a4`, `a3`, `a2`, `a1`, `a0`. `landscape: true` = orizzontale.
- `show_characteristics`: `false` (default) o `true`; se vero disegna la tabella caratteristiche per circuito in italiano subito sopra il cartiglio (24 righe: Sigla utenza, Descrizione, Potenza contemporanea [kW], Corrente (Ib) [A], CosFi, Coeff. di contemporaneità [%], Schema funzionale, Marca, Modello, Esecuzione, Tipologia, In max/min/Reg. [A], Im max/min/Reg. [A], P.d.I. / Curva [kA], Id max/min/Reg./Classe [A], Polarità, Caduta di tensione percentuale [%], Voltmetro/Amperometro, Sigla, Lunghezza [m], Posa, K correttivi (K1,K2,K3,K4), Sezione [mmq], Portata (Iz) [A]). Le celle sono modificabili cliccandole sul canvas. Il campo è opzionale e i file precedenti senza questo campo si aprono con `false`.
- Dimensioni in millimetri: A4 297×210, A3 420×297, A2 594×420, A1 841×594, A0 1189×841 (orizzontale).
- Le modifiche tra unifilare e multifilare ricalcolano l'indice dei pin dei cavi per mantenere il file valido.

## Elemento (`elements[]`)

```json
{
  "id": 12,
  "symbol": "mtd_2p",
  "x": 162.0,
  "y": 255.0,
  "rotation": 0.0,
  "scale_x": 1.0,
  "scale_y": 1.0,
  "tag": "Q2",
  "label": "C16 2P 30mA · Prese",
  "notes": "",
  "label_offset": null,
  "fields": { "In": "16 A", "IΔn": "30 mA", "tipo": "A", "curva": "C" }
}
```

- `x`, `y`: centro del simbolo in millimetri dall'angolo superiore sinistro della tavola (`y` verso il basso).
- `rotation`: rotazione oraria in gradi (0, 90, 180, 270 tipici).
- `scale_x`, `scale_y`: stiramento del simbolo (per esempio una sbarra larga 540 mm = `scale_x: 9.0` su `sbarra_bt` larga 60 mm).
- `symbol`: **id stabile** del simbolo nella libreria (`crates/core/src/symbols.rs`). Gli id sono univoci, in `snake_case`, non vengono mai rinominati: aggiungere simboli nuovi non cambia quelli esistenti, quindi i file `.ecsch` continuano ad aprirsi. Un id sconosciuto viene rifiutato con un errore che indica tavola, elemento e simbolo.
- `tag`: sigla del componente (`Q1`, `KM101`, `M1`, `PV1`...). Può ripetersi su simboli diversi dello stesso dispositivo (es. contattore `KM101`, bobina `KM101`, contatto ausiliario `KM101`), come negli schemi reali; è invece errore ripetere la stessa sigla sullo stesso simbolo nella stessa tavola.
- `label`: descrizione mostrata accanto al simbolo; può contenere `\n`.
- `label_offset`: `null` = posizione automatica di lato al simbolo (destra, sinistra, alto, basso evitando collisioni); `[dx, dy]` = offset in mm dal centro dell'elemento, impostato trascinando l'etichetta sulla tavola. L'etichetta resta solidale all'elemento quando lo si sposta.
- `fields`: mappa libera di dati tecnici. Per la tabella caratteristiche del cartiglio si usano chiavi italiane canoniche: `Descrizione`, `Potenza`, `Ib`, `CosFi`, `Coeff. contemporaneità`, `Schema funzionale`, `Marca`, `Modello`, `Esecuzione`, `Tipologia`, `In`, `Im`, `P.d.I.`, `Curva`, `Id / Classe`, `Polarità`, `Caduta di tensione`, `Voltmetro/Amperometro`, `Cavo`, `Lunghezza`, `Posa`, `K correttivi`, `Sezione`, `Portata (Iz)`. In `P.d.I.` e `Curva` si inseriscono rispettivamente il potere di interruzione in kA e la curva (es. `C`, `N.C.`, `gG`); `Id / Classe` può contenere la terna completa (es. `0,03 - Cl. A`). Se un campo manca, la cella viene dedotta da etichetta, simbolo, tipo e cavi collegati; `---` indica un valore non disponibile, mentre `Schema funzionale` e `Voltmetro/Amperometro` restano vuoti se non compilati.

## Cavo (`wires[]`)

```json
{
  "id": 44,
  "from": { "type": "pin", "element": 12, "pin": 1 },
  "to": { "type": "pin", "element": 13, "pin": 0 },
  "waypoints": [[162.0, 290.0]],
  "kind": "ac",
  "conductors": 3,
  "sections": "3G2.5",
  "label": "Luci camere",
  "phases": ["L", "N", "PE"]
}
```

- Estremi `Endpoint`:
  - `{"type":"pin","element":<id>,"pin":<indice>}` — agganciato a un pin del simbolo: segue automaticamente l'elemento quando viene spostato o ruotato.
  - `{"type":"point","x":<mm>,"y":<mm>}` — punto libero sulla tavola.
  - L'indice `pin` si riferisce all'elenco pin del modo della tavola (`pins_single` per unifilare, `pins_multi` per multifilare).
- `waypoints`: punti intermedi in mm. Con l'instradamento ortogonale attivo, un cavo senza waypoint tra due estremi disallineati riceve automaticamente un gomito.
- `kind`: `ac`, `dc_plus`, `dc_minus`, `neutral`, `pe`, `control`, `data`, `earth`, `signal`.
- `conductors`: numero di conduttori (1–32). In unifilare >1 disegna le tacche multipolare; in multifilare disegna conduttori paralleli affiancati e colorati per ruolo.
- `sections`: designazione cavo (es. `3G2.5`, `2x6`).
- `phases`: etichette dei singoli conduttori per il multifilare (se vuoto: automatiche `L1/L2/L3/N/PE`, `DC+/DC−`, ...).

## Testo (`texts[]`)

```json
{ "id": 70, "x": 18.0, "y": 357.5, "text": "Note di progetto...", "size": 2.05, "bold": false }
```

Testo libero in millimetri; `size` è l'altezza in mm.

## Compatibilità e regole di validazione

Al caricamento (`Project::from_ecsch`) vengono verificati:

1. `format == "ecsch"` e `version <= 1`.
2. Almeno una tavola; titoli vuoti vengono sostituiti con `Tavola N`.
3. Id di pagina, elemento, cavo e testo presenti e unici; `next_id` ricalcolato.
4. Ogni `symbol` esiste nella libreria.
5. Ogni estremo `pin` punta a un elemento esistente e a un indice valido per il modo della tavola.
6. `conductors` normalizzato (0 → 1) e limitato a 32; waypoint e coordinate finiti.

Il file salvato è JSON con indentazione a 2 spazi ed è stabile: salvare un progetto appena caricato produce lo stesso testo.

## Aggiungere simboli senza rompere i file

- Aggiungere una nuova voce in `build_symbols()` in `crates/core/src/symbols.rs` con un **nuovo id** univoco; non rinominare né riusare id esistenti.
- Il test `registry_has_unique_stable_ids_and_covers_all_categories` fallisce se compaiono id duplicati/vuoti o se mancano i simboli chiave.
- I file `.ecsch` continuano ad aprire i simboli esistenti con gli stessi id; i nuovi sono disponibili nella palette e nel catalogo.
