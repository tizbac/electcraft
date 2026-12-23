# Ricerca: schemi unifilari e multifilari e simboli secondo le norme CEI

Documento di sintesi della ricerca svolta per ElectCraft, con i riferimenti normativi, le convenzioni di disegno e le scelte implementative. Le fonti web consultate sono elencate in fondo.

## 1. Schema unifilare e schema multifilare

### Schema unifilare
Lo **schema unifilare** (o *single-line diagram*) rappresenta un impianto elettrico con **una sola linea per circuito**: non mostra ogni singolo conduttore ma il percorso dell'energia dalla sorgente ai carichi, con i dispositivi di protezione, manovra, misura e sezionamento inseriti in serie. È il documento di sintesi del progetto: serve per distribuzione, coordinamento delle protezioni, sezioni dei cavi, tarature, verifica delle sovratensioni e delle correnti di corto circuito.

Struttura tipica (dall'alto verso il basso o da sinistra a destra):
1. **Sorgente**: rete pubblica BT/MT, cabina di trasformazione, generatore, gruppo elettrogeno, UPS, inverter fotovoltaico, batteria.
2. **Misura e consegna**: contatore di scambio M1, contatore di produzione M2, punto di consegna (POD), TA/TV se MT.
3. **Dispositivo generale (DG)** e protezioni generali: interruttore automatico, sezionatore, differenziale, SPD.
4. **Sbarra** principale (busbar) con derivazioni verso le partenze.
5. **Partenze**: interruttori magnetotermici/differenziali, fusibili, sezionatori, contattori, ciascuno con la propria utenza o sottoquadro.
6. **Utenze**: lampade, prese, motori, inverter, batterie, carichi, sottoquadri.
7. **Terra e protezione**: collettore equipotenziale, dispersore, SPD collegati a terra.
8. **Annotazioni**: sigle (Q1, KM1, M1, PV1...), caratteristiche (C16 2P 30 mA tipo A, 6 kA), sezione del cavo, note e legenda. Nei quadri più articolati sotto il diagramma (subito sopra il cartiglio) si usa una **tabella caratteristiche per circuito** in italiano con 24 righe fisse: Sigla utenza, Descrizione, Potenza contemporanea [kW], Corrente (Ib) [A], CosFi, Coeff. di contemporaneità [%], Schema funzionale; MARCA, MODELLO, ESECUZIONE, TIPOLOGIA, In max/min/Reg. [A], Im max/min/Reg. [A], P.d.I. / Curva [kA], Id max/min/Reg./Classe [A]; Polarità, CADUTA DI TENSIONE PERCENTUALE [%], VOLTMETRO / AMPEROMETRO; SIGLA cavo, LUNGHEZZA [m], POSA, K CORRETTIVI (K1,K2,K3,K4), Sezione [mmq], Portata (Iz) [A]. In ElectCraft la tabella è opzionale per tavola (`show_characteristics`) e le celle sono modificabili direttamente sul canvas.

### Schema multifilare
Lo **schema multifilare** (o *multi-line diagram*) disegna **separatamente ogni conduttore e ogni polo**: L1, L2, L3, N, PE, polo positivo e negativo DC, contatti di comando. È usato per:
- circuiti di comando e controllo (avvio diretto motore, inversione di marcia, stella-triangolo, autoritenute, interblocchi);
- collegamenti dei morsetti e verifiche di cablaggio;
- comando luce da più punti (interruttore, deviatore, invertitore);
- circuiti con neutro e conduttore di protezione distinti (presa 2P+T, motore trifase + PE).

I simboli multipolari (magnetotermico 3P/4P, differenziale 4P, contattore 3P, morsettiere) mostrano i poli separati affiancati; i cavi multipolari possono essere disegnati come fascio di conduttori paralleli con etichette L1/L2/L3/N/PE e colori per ruolo (neutro blu, PE verde, DC+ rosso, DC− blu).

### Differenze operative
| Aspetto | Unifilare | Multifilare |
|---|---|---|
| Linee | una per circuito | una per conduttore/polo |
| Uso principale | distribuzione, protezioni, sezioni, coordinamento | comando, cablaggio, verifica conduttori |
| Simboli multipolari | compatti con tacche o indicazione poli | poli separati |
| Cavi | singola linea con eventuali tacche e sezione | conduttori paralleli etichettati |
| Riferimenti | CEI 3-23, CEI 3-33, CEI 64-8 | CEI 3-33, CEI 3-39 |

In ElectCraft il tipo si sceglie per tavola (`kind`: unifilare, multifilare, funzionale, planimetria, cabina MT/BT, fotovoltaico, legenda, distinta); il progetto può contenere **più tavole** (schede in alto) salvate tutte nello stesso `.ecsch`.

## 2. Norme e riferimenti tecnici

### Segni grafici e documenti elettrotecnici
- **CEI 3-14** — Segni grafici per schemi, Parte 2: elementi dei segni grafici, segni distintivi e di uso generale.
- **CEI 3-15** — Parte 3: conduttori e dispositivi di connessione (linee, giunzioni, morsetti, terra).
- **CEI 3-16** — Parte 4: componenti passivi (resistori, condensatori, diodi, induttori).
- **CEI 3-18** — Parte 6: produzione, trasformazione e conversione dell'energia (generatori, trasformatori, convertitori, pile/batterie).
- **CEI 3-19** — Parte 7: apparecchiature e dispositivi di comando e protezione (interruttori, sezionatori, contattori, relè, fusibili, scaricatori).
- **CEI 3-20** — Parte 8: strumenti di misura, lampade e dispositivi di segnalazione.
- **CEI 3-23** — Parte 11: schemi e piani d'installazione architettonici e topografici (simboli per planimetrie e impianti civili: interruttori, deviatori, prese, lampade, quadro, dispersore, pozzetto).
- **CEI 3-25** — Parte 1: generalità.
- **CEI 3-33** — schemi circuitali (distinzione tra schema unifilare, multifilare e funzionale).
- **CEI 3-35** — preparazione di diagrammi funzionali per sistemi di comando e controllo.
- **CEI 3-36 / 3-38 / 3-39 / 3-42** — documenti elettrotecnici: prescrizioni generali, schemi orientati alla funzione (CEI 3-38), schemi/tabelle/liste di connessione (CEI 3-39), documenti di disposizione e installazione (CEI 3-42).

### Impianti e sicurezza
- **CEI 64-8** (IEC 60364) — impianti elettrici utilizzatori a tensione nominale ≤ 1000 V AC / 1500 V DC:
  - art. 433.1: coordinamento `Ib ≤ In ≤ Iz` tra corrente d'impiego, dispositivo di protezione e portata del cavo;
  - sez. 411 / 411.3.2.2: tempi di interruzione (0,4 s circuiti finali ≤ 32 A in TN; 5 s distribuzione);
  - sez. 443: protezione contro le sovratensioni (SPD tipo 1, 2, 3, 1+2) in base al rischio e alla presenza di LPS;
  - sez. 525: caduta di tensione (valori tipici 3% per illuminazione, 5% per altri usi da origine impianto);
  - sez. 542/543/544: impianto di terra, conduttori di protezione e sezione del PE (tabella 54.2 / IEC 60364-5-54).
- **CEI 64-8 sez. 712 / IEC 60364-7-712** e **CEI 82-25 / IEC TS 62548** — impianti fotovoltaici e sistemi di accumulo: stringhe, fusibili gPV, sezionatori DC, SPD DC, inverter, differenziali tipo A/F/B, SPI/DDI.
- **CEI 0-16** — regola tecnica di connessione alla rete MT (cabine di trasformazione MT/BT, protezioni MT, TA/TV, sezionatori di terra, trasformatore, sbarra BT).
- **CEI 0-21** — regola tecnica di connessione degli utenti attivi in BT: dispositivo generale DG, dispositivo di generatore DDG, protezione di interfaccia SPI, dispositivo di interfaccia DDI, contatori M1 (scambio) e M2 (produzione); fino a 11,08 kW complessivi (accumulo incluso) e non oltre 3 inverter SPI/DDI possono essere integrate nell'inverter certificato; sopra 20 kW il DDI ha dispositivo di backup.
- **IEC 60364-5-52** — portata dei cavi, fattori di correzione per temperatura e raggruppamento, metodi di posa (B1, B2, C, E, F).
- **IEC 60909** — calcolo delle correnti di corto circuito (fattori di tensione `c_max`, `c_min`).
- **IEC 61643 / CLC/TS 51643-32** — scaricatori di sovratensione SPD AC e DC.
- **UNI 9795 / CEI 3-23** — rivelazione incendi e simboli di sicurezza.

## 3. Simboli implementati in ElectCraft

La libreria contiene **313 simboli** con **id stabili e univoci** (documentati in [simboli.md](simboli.md)), suddivisi in 9 categorie:

0. **Convenzioni di disegno (CEI 3-19 / CEI EN 60617)** — interruttori automatici: contatto con croce sul contatto fisso, lama obliqua con quadratino nero di manovra e blocco sganciatori a riquadri (sganciatore termico a gradino per la lamina bimetallica, sganciatore magnetico a semicerchio per la bobina; terzo riquadro `IΔ` per il differenziale); differenziale puro con toroide e `IΔ`; sezionatori con barretta fissa a T e lama aperta; fusibili con rettangolo attraversato dalla linea; contattori con semicerchio dell'azionatore; SPD con rettangolo contenente freccia/triangolo rivolto verso il basso, barretta orizzontale e simbolo di terra subito sotto; relè termico con elementi termici a gradino; TA/TV, trasformatore a due cerchi intersecati.
1. **Rete e distribuzione** — rete BT/MT, cabina di consegna, trasformatore MT/BT, trasformatore di isolamento, TV/TA, generatore, gruppo elettrogeno, UPS, alimentatore DC 24 V, raddrizzatore/caricabatteria, convertitore DC/DC, contatori, POD, sbarre BT/MT/DC, DDI/SPI CEI 0-21, DG/DDG, sezionatore di terra MT, interruttore e sezionatore MT, relè di protezione ANSI, commutatore rete/ATS, rifasamento, strumenti (voltmetro, amperometro, cosfimetro, analizzatore di rete, IMD, spia tensione).
2. **Protezioni e interruttori** — magnetotermici 1P, 1P+N, 2P, 3P, 3P+N, 4P; magnetotermici differenziali (RCBO) 1P+N, 2P, 3P+N, 4P; differenziali puri 2P/4P; scatolati MCCB 3P/4P; aperti ACB 3P/4P; fusibili 1P/3P/NH/gPV (con simbolo dedicato `fusibile_fotovoltaico`); sezionatori 1P–4P, sotto carico, IMS, portafusibili, emergenza, batteria; contattori 3P/4P/ausiliario; relè termico, MPCB, avviatore diretto, soft starter, VFD; SPD tipo 1, 2, 1+2, 3, DC, con fusibile; bobine sgancio/chiusura, contatti ausiliari, segnale scatto, relè tensione/mancanza fase/priorità carichi, AFDD, pulsante di emergenza.
3. **Fotovoltaico e accumulo** — modulo e stringa PV, quadro DC/string box, sezionatore e interruttore DC, inverter monofase/trifase/ibrido/batteria AC-coupled, batteria, banco batterie con BMS, BMS, ottimizzatore/diodo, carichi backup, contatori M1/M2, SPI CEI 0-21, combinatore stringhe.
4. **Utilizzatori e carichi** — lampade (punto luce, parete, plafoniera LED, faro, striscia LED, emergenza, uscita, segnapasso), prese 10/16 A, Schuko, bipasso, industriali 3P+T, 3P+N+T, CEE 63 A, interbloccate, USB/TV/telefono/dati, motori monofase/trifase/con freno, pompa, ventilatore, compressore, condizionatore, UTA, caldaia, piano cottura, forno, lavatrice, wallbox EV, ascensore, cancello, carico generico, resistenza, fancoil, pompa di calore.
5. **Comandi civili** — interruttore unipolare/bipolare, deviatore, invertitore, pulsanti NA/NC/con spia, relè passo-passo, relè, temporizzatore, crepuscolare, sensore PIR, fotocellula, dimmer, campanello, ronzatore, citofono, videocitofono, apriporta, trasformatore campanelli, termostato, valvola termostatica, pulsantiera.
6. **Simboli estesi CEI / EN 60617** — strumenti (voltmetro, amperometro con TA, frequenzimetro con TA, multimetro, cosfimetro), relè differenziale con toroide, dispositivi di comando relè a massima/minima corrente `I>`/`I<` e massima/minima tensione `U>`/`U<`, bobine relè temporizzate/ad aggancio meccanico/a rimanenza/ad orologio, sezionatori di terra e rotativi, comando motorizzato, meccanismo a sgancio libero, attuatore rotativo, chiave, interruttore orario, interblocco meccanico rete/GE, commutatore, trasformatori a due avvolgimenti/di sicurezza/trifase D-Y/a tre avvolgimenti, varianti di interruttori (magnetico, termico, magnetico differenziale, estraibile, con sganciatori, MT 50/51/51N), blocchi termico/elettromagnetico/differenziale, presenza tensione, terra di protezione, contatti ausiliari e contattori con combinazioni 1NA…8NA/8NC/SC, partenza fornitura, contatore ente, conduttura trifase con neutro, classe II, simbolo di estraibile, condensatore, alimentatore/accoppiatore/gateway KNX e gateway DALI.
7. **Impianti e strutture** — quadri (elettrico, principale, sottoquadro, macchina), cassetta di derivazione, scatole incasso/parete, pozzetto, canalina, passerella, linea aerea, cavo interrato, barra di terra, nodo equipotenziale, dispersore, collegamento di terra.
8. **Rivelazione e sicurezza** — rilevatori fumo/calore/gas/allagamento, contatto magnetico, sirena, centrale antifurto/antincendio, pulsante allarme/evacuazione, tastiera, volumetrico, telecamera TVCC, controllo accessi, altoparlante, diffusore.
9. **Automazione industriale** — contatti NA/NC/commutazione, selettori 2/3 posizioni, fine corsa, pressostato, flussostato, galleggiante, bobine relè/contattore, relè temporizzato, PLC, modulo I/O, HMI, bus di campo, PT100, trasduttori pressione/livello/portata, elettrovalvola, serranda motorizzata, servomotore, encoder, resistenza riscaldante.
10. **Terra, connessioni e schema** — giunzione, morsetto, morsettiera, connettore, riferimento ad altra pagina, punto di misura, blocco funzione.

## 4. Fotovoltaico, batterie e protezioni: criteri rappresentati

- **Lato DC**: stringhe di moduli in serie; fusibili gPV (necessari da 3 stringhe in parallelo, 1,5–2,4 × Isc e ≤ fusibile massimo del modulo); sezionatore DC (anche integrato nell'inverter); SPD DC con Uc superiore alla Voc a freddo; diodi/ottimizzatori.
- **Inverter**: monofase fino a ~6 kW (10 kW se concesso dal distributore), trifase oltre; inverter ibrido con batteria sul lato DC; retrofit AC-coupled con inverter batteria separato.
- **Accumulo**: batteria/banco con BMS, sezionamento e protezioni dedicate; contatore M2/M1 e regole GSE/ARERA per l'energia immessa.
- **Lato AC**: interruttore con corrente ≥ Iac,max dell'inverter (o P/(0,9·√3·U)); differenziale tipo B per inverter transformerless senza dichiarazione di compatibilità tipo A, altrimenti tipo A/F; SPD tipo 2 (o 1+2 se LPS/tetto esposto); SPI/DDI CEI 0-21; contatori M1 (scambio) e M2 (produzione); DG utenza a valle.
- **Cabina MT/BT**: rete MT, sezionatore MT, interruttore MT con TA/TV e relè 50/51-51N-67, trasformatore con uk% e pcu%, sezionatore di terra MT, ACB/MCCB lato BT, sbarra, partenze, rifasamento, SPD tipo 1+2, terra.

## 5. Calcolo della corrente di corto circuito presunta e sezioni dei conduttori

ElectCraft include il modulo `electcraft-core::calc` (usato dalla finestra **Calcolo** e dalla CLI `electcraft-cli calc`).

### Corrente d'impiego
- Monofase: `Ib = P / (U · cosφ · η)`.
- Trifase: `Ib = P / (√3 · U · cosφ · η)`.
- Se l'utente indica una corrente `I` > 0, questa sostituisce il calcolo da potenza.

### Protezione e portata
- Scelta di `In` standard (6, 10, 13, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125, 160, 200, 250, 320, 400, 500, 630, 800, 1000, 1250 A) se non fissato.
- Portata corretta: `Iz = Iz_base · kt · kg · n_parallelo`, con:
  - `Iz_base` da tabelle IEC 60364-5-52 per rame, 3 conduttori carichi, 30 °C, metodi B1/B2/C/E/F (alluminio ≈ 0,78 × rame);
  - `kt` fattore temperatura ambiente (PVC e XLPE, interpolato);
  - `kg` fattore di raggruppamento (tabella B.52.17, circuiti raggruppati).
- Verifica `Ib ≤ In ≤ Iz`.

### Caduta di tensione (CEI 64-8 sez. 525)
`ΔV = k · Ib · L · (R cosφ + X sinφ)` con `k = 2` (monofase) o `√3` (trifase), `R = ρ L / S`, `ρ_Cu = 0,0225 Ω·mm²/m`, `ρ_Al = 0,036`, `X = 0,08 mΩ/m`. Limiti predefiniti: 3% illuminazione, 5% altri usi (sovrascrivibili).

### Corrente di corto circuito presunta (IEC 60909)
- **Trasformatore MT/BT**: `Z_T = uk% · U² / (100 · S)`, `R_T = pcu% · U² / (100 · S)`, `X_T = √(Z_T² − R_T²)`; `Icc3 = c · U / (√3 · |Z|)` (per trasformatore: `S / (√3 · U · uk)` al secondario).
- **Icc nota all'origine**: `Z_sorgente = c_max · U / (√3 · Icc)` (trifase) o `c_max · U / Icc` (monofase), ripartita con rapporto R/X.
- **Cavo**: `R = ρ20 · L / (S · n_parallelo)` (`ρ20 Cu = 0,0178`, `Al = 0,0286 Ω·mm²/m`), `X = 0,08 mΩ/m · L / n_parallelo`.
- **A fondo linea**: `Icc3 = c · U / (√3 · |Z_sorgente + Z_cavo|)`.
- **Fase-neutro**: `Icc1 = c · (U/√3) / (2 · |Z_sorgente + Z_cavo|)` in ipotesi cautelativa di impedenza del neutro uguale a quella della fase; `c_max = 1,05`, `c_min = 0,95` per la corrente minima di guasto.
- **Verifiche**: `Icu ≥ Icc` all'origine; soglia magnetica della curva (B 5×In, C 10×In, D 20×In, K 14×In, Z 3×In) confrontata con la `Icc1` minima a fondo linea; verifica adiabatica `S ≥ Icc·√t / k` (k = 115 rame PVC, 143 rame XLPE, 76 alluminio PVC, 94 alluminio XLPE; t = 0,05 s se la soglia magnetica è raggiunta, altrimenti il tempo convenzionale indicato, tipicamente 0,4 s per circuiti finali e 5 s per distribuzione).
- **Sezione PE** (CEI 64-8 / IEC 60364-5-54): `S ≤ 16 → S_PE = S`; `16 < S ≤ 35 → 16 mm²`; `S > 35 → S/2` arrotondata alla sezione standard superiore.
- **Scelta automatica**: la più piccola sezione standard (1,5 … 300 mm²) che rispetta sezione minima del tipo di carico, portata corretta e caduta di tensione; in caso di sezione fissata troppo piccola vengono segnalate le verifiche non superate.

> I calcoli sono uno strumento preliminare di supporto: vanno sempre verificati con le tabelle normative complete, le condizioni reali di posa, i dati dei costruttori e la relazione firmata di un professionista abilitato.

## 6. Esempi inclusi nel progetto

- `examples/civile_appartamento.ecsch` (4 tavole) — unifilare appartamento A2 con 10 linee, SPD e terra; multifilare luce commutata a 3 punti + presa L/N/PE; legenda; distinta.
- `examples/industriale_quadro.ecsch` (6 tavole) — cabina MT/BT 20/0,4 kV 630 kVA con ACB e 10 partenze (A1); multifilare avvio diretto motore; multifilare inversione di marcia con interblocco; schema funzionale PLC e campo; legenda; distinta.
- `examples/fotovoltaico_accumulo.ecsch` (5 tavole) — FV residenziale ibrido con batteria; retrofit AC-coupled; FV trifase 100 kW con cabina MT/BT; legenda; distinta.
- `examples/universita_quadro.ecsch` (4 tavole) — quadro generale edificio universitario con misure, SPD, sgancio emergenza, GE/interblocco e quadro illuminazione KNX/DALI; legenda; distinta.
- `examples/catalogo_simboli.ecsch` (12 tavole) — tutti i 313 simboli ordinati per categoria con id stabile e nome.

## 7. Fonti consultate

- Edilportale, *Impianti elettrici, le norme Cei sui segni grafici* — elenco CEI 3-14, 3-15, 3-16, 3-18, 3-19, 3-20, 3-23, 3-25, 3-35…3-42: <https://www.edilportale.com/news/2002/03/normativa/impianti-elettrici-le-norme-cei-sui-segni-grafici_2169_15.html>
- ACCA Software / Biblus, *Simboli elettrici — segni grafici per disegni e schemi (impianti civili, schema unifilare)*: <https://biblus.acca.it/wp-content/uploads/2018/03/Simboli-elettrici.pdf>
- Vimar, *Simboli CEI per la progettazione di impianti elettrici* (categorie: comandi, prese, rivelazione, segnalazione, illuminazione, centralini, quadri, terra): <https://www.vimar.com/it/it/simboli-cei-per-la-progettazione-di-impianti-elettrici-421132.html>
- TecnoLogica, *Simbolo elettrico* (tabella simboli CEI 3-23): <https://www.tecnologica.altervista.org/php5/index.php?title=Simbolo_elettrico>
- Sunnix, *Schema unifilare di un impianto fotovoltaico: parti e regole (CEI 0-21)*: <https://sunnix.it/schema-unifilare-fotovoltaico>
- Quadrista, *Quadro elettrico per fotovoltaico: schema, SPD, sezionamento AC, interfaccia CEI 0-21*: <https://quadrista.com/quadro-elettrico-fotovoltaico>
- e-distribuzione, *Schema elettrico unifilare* (esempi di connessione impianti di produzione): <https://www.e-distribuzione.it/a-chi-ci-rivolgiamo/produttori/Modulistica_e_Informative/schema-elettrico-unifilare-.html>
- Forum e dispense su differenza schema unifilare/multifilare (ricerca web): <https://energierinnovabili.forumcommunity.net/?t=10742937>
