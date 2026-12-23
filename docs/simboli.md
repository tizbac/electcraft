# Libreria simboli ElectCraft

Catalogo completo dei **313 simboli** disponibili in ElectCraft. Ogni simbolo ha un **id stabile e univoco** (chiave usata nei file `.ecsch`): gli id non vengono mai rinominati o riutilizzati, così i progetti continuano ad aprirsi quando la libreria cresce. I riferimenti CEI sono indicativi del tipo di segno grafico (CEI 3-14, 3-15, 3-16, 3-18, 3-19, 3-20, 3-23, 3-33, 3-39, CEI 64-8, CEI 0-16, CEI 0-21, CEI 82-25, IEC 61643, IEC 60364-7-712, IEC TS 62548).

Genera questo elenco con `electcraft-cli symbols --json` oppure esporta il catalogo grafico con `electcraft-cli export-library -o catalogo.svg`. Nel programma tutte le categorie sono nella palette **Simboli CEI** a sinistra, con ricerca e anteprima.

## Indice

- [Rete e distribuzione](#rete-e-distribuzione) (50)
- [Protezioni e interruttori](#protezioni-e-interruttori) (82)
- [Fotovoltaico e accumulo](#fotovoltaico-e-accumulo) (20)
- [Utilizzatori e carichi](#utilizzatori-e-carichi) (41)
- [Comandi civili](#comandi-civili) (24)
- [Impianti e strutture](#impianti-e-strutture) (18)
- [Rivelazione e sicurezza](#rivelazione-e-sicurezza) (16)
- [Automazione industriale](#automazione-industriale) (53)
- [Terra, connessioni e schema](#terra-connessioni-e-schema) (9)

## Rete e distribuzione

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `alimentatore_dc` | Alimentatore DC 24 V | `PS` | CEI 3-18 | alimentatore 24vdc power supply ps |
| `amperometro` | Amperometro | `A` | CEI 3-20 | amperometro corrente a misura |
| `amperometro_con_ta` | Amperometro con trasformatore amperometrico | `A` | CEI 3-20 | amperometro trasformatore amperometrico ta corrente |
| `analizzatore_rete` | Analizzatore di rete / multimetro | `PQM` | CEI 3-20 | analizzatore rete multimetro power quality pqm |
| `cabina_consegna` | Cabina di consegna MT | `QF` | CEI 0-16 | cabina consegna mt cabina utente |
| `commutatore` | Commutatore | `S` | CEI 3-19 | commutatore selettore cambio sorgente |
| `commutatore_rete` | Commutatore di rete / ATS | `ATS` | CEI 3-19 | ats commutatore rete generatore cambio sorgente |
| `condensatore` | Condensatore | `C` | CEI 3-16 | condensatore capacita rifasamento |
| `contatore` | Contatore di energia | `M` | CEI 3-20 | contatore energia kwh m1 m2 meter |
| `contatore_ente` | Contatore dell'ente distributore | `M1` | CEI 0-21 | contatore ente distributore m1 kwh rete |
| `convertitore_dc_dc` | Convertitore DC/DC | `U` | CEI 3-18 | convertitore dc dc mppt |
| `cosfimetro` | Cosfimetro | `cosφ` | CEI 3-20 | cosfimetro cosphi |
| `ddi_spi` | Dispositivo di interfaccia CEI 0-21 (DDI/SPI) | `DDI` | CEI 0-21 | ddi spi interfaccia cei 0-21 protezione rete |
| `dispositivo_generale` | Dispositivo generale (DG) | `DG` | CEI 0-21 | dg dispositivo generale utenza |
| `dispositivo_generatore` | Dispositivo di generatore (DDG) | `DDG` | CEI 0-21 | ddg dispositivo generatore produzione |
| `frequenzimetro` | Frequenzimetro | `Hz` | CEI 3-20 | frequenzimetro hz frequenza misura |
| `frequenzimetro_con_ta` | Frequenzimetro con trasformatore amperometrico | `Hz` | CEI 3-20 | frequenzimetro hz trasformatore amperometrico ta |
| `generatore` | Generatore / alternatore | `G` | CEI 3-18 | generatore alternatore gruppo elettrogeno ge |
| `gruppo_elettrogeno` | Gruppo elettrogeno | `GE` | CEI 3-18 | ge generatore emergenza diesel motore |
| `gruppo_rifasamento` | Batteria rifasamento | `C` | CEI 3-16 | rifasamento condensatori capacitor kvar cosphi |
| `interblocco_meccanico` | Interblocco meccanico tra rete e GE | `Q` | CEI 3-19 | interblocco meccanico rete generatore ge lockswitch |
| `interruttore_mt` | Interruttore automatico MT | `Q` | CEI 3-19 | interruttore automatico mt media tensione |
| `interruttore_mt_protezione` | Interruttore automatico MT con protezioni 50/51/51N | `Q` | CEI 0-16 | interruttore mt protezione 50 51 51n rele |
| `multimetro` | Multimetro | `Mult` | CEI 3-20 | multimetro tester misura v a ohm |
| `partenza_fornitura` | Partenza fornitura distributore | `POD` | CEI 0-21 | partenza fornitura distributore allaccio pod |
| `presenza_tensione` | Presenza tensione | `V` | CEI 3-20 | presenza tensione voltmetro spia v |
| `punto_consegna` | Punto di consegna (POD) | `POD` | CEI 0-21 | pod punto consegna prelievo immissione |
| `raddrizzatore` | Raddrizzatore / caricabatteria | `U` | CEI 3-18 | raddrizzatore caricabatteria caricatore |
| `rele_protezione` | Relè di protezione (ANSI 50/51…) | `K` | CEI 0-16 | rele protezione 50 51 51n 67 27 59 81 ansi |
| `rete_bt` | Rete pubblica BT | `G` | CEI 3-18 | rete enel distributore contatore bt 230 400v grid |
| `rete_mt` | Rete pubblica MT | `G` | CEI 3-18 | rete mt media tensione 20kv 15kv pylon |
| `rilevatore_isolamento` | Rilevatore di isolamento (IMD) | `IMD` | IEC 61557-8 | imd rilevatore isolamento dc terra |
| `sbarra_bt` | Sbarra principale BT | `SB` | CEI 3-15 | sbarra busbar bt principale distribuzione |
| `sbarra_dc` | Sbarra DC (+/−) | `SB` | CEI 3-15 | sbarra dc busbar fotovoltaico batteria |
| `sbarra_mt` | Sbarra MT | `SB` | CEI 3-15 | sbarra busbar mt media tensione |
| `sezionatore_mt` | Sezionatore MT | `QS` | CEI 3-19 | sezionatore mt media tensione |
| `sezionatore_sotto_carico_mt` | Sezionatore sotto carico MT | `QS` | CEI 3-19 | sezionatore sotto carico mt |
| `sezionatore_terra_mt` | Sezionatore di terra MT | `QS` | CEI 3-19 | sezionatore terra mt messa a terra |
| `spia_tensione` | Spia presenza tensione | `H` | CEI 3-20 | spia presenza tensione lampada segnalazione |
| `trasformatore` | Trasformatore MT/BT | `T` | CEI 3-18 | trasformatore trafo mt bt dyn11 20/0.4kv 15/0.4kv |
| `trasformatore_amperometrico` | Trasformatore amperometrico (TA) | `TA` | CEI 3-18 | trasformatore amperometrico ta corrente |
| `trasformatore_due_avvolgimenti` | Trasformatore a due avvolgimenti | `T` | CEI 3-18 | trasformatore due avvolgimenti generico |
| `trasformatore_isolamento` | Trasformatore di isolamento | `T` | CEI 3-18 | trasformatore isolamento separazione 1:1 |
| `trasformatore_sicurezza` | Trasformatore di sicurezza | `T` | CEI 3-18 · CEI 61558 | trasformatore sicurezza isolamento schermo |
| `trasformatore_ta` | Trasformatore di corrente (TA) | `TA` | CEI 3-18 | ta corrente amperometrico ct misura |
| `trasformatore_tre_avvolgimenti` | Trasformatore a tre avvolgimenti | `T` | CEI 3-18 | trasformatore tre avvolgimenti terziario |
| `trasformatore_trifase` | Trasformatore trifase (D/Y) con neutro | `T` | CEI 3-18 | trasformatore trifase triangolo stella dyn neutro |
| `trasformatore_tv` | Trasformatore di tensione (TV) | `TV` | CEI 3-18 | tv ta tensione misura vt |
| `ups` | UPS / gruppo di continuità | `UPS` | CEI 3-18 | ups continuita batteria no-break |
| `voltmetro` | Voltmetro | `V` | CEI 3-20 | voltmetro tensione v misura |

## Protezioni e interruttori

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `acb_3p` | Interruttore automatico aperto 3P | `Q` | CEI 3-19 · CEI 60947-2 | acb interruttore aperto aria 3p 2000a |
| `acb_4p` | Interruttore automatico aperto 4P | `Q` | CEI 3-19 · CEI 60947-2 | acb interruttore aperto aria 4p 2000a |
| `afdd` | Rilevatore di archi AFDD | `Q` | CEI 64-8 | afdd rilevatore archi serie |
| `avviatore_motore` | Avviatore diretto motore (KM+F) | `QM` | CEI 3-19 | avviatore diretto motore starter contattore termico |
| `blocco_differenziale` | Blocco differenziale | `F` | CEI 3-19 | blocco differenziale id |
| `blocco_elettromagnetico` | Blocco elettromagnetico | `F` | CEI 3-19 | blocco elettromagnetico sganciatore magnetico |
| `blocco_termico` | Blocco termico | `F` | CEI 3-19 | blocco termico sganciatore termico |
| `bobina_chiusura` | Bobina di chiusura | `Y` | CEI 3-19 | bobina chiusura |
| `bobina_sgancio` | Bobina di sgancio / shunt trip | `Y` | CEI 3-19 | bobina sgancio shunt trip apertura |
| `contatto_ausiliario` | Contatto ausiliario | `Q` | CEI 3-19 | contatto ausiliario 11-12 13-14 21-22 |
| `contattore_1na` | Contattore con contatti 1NA | `KM` | CEI 3-19 | contattore con contatti 1na ausiliari |
| `contattore_1na_1nc` | Contattore con contatti 1NA e 1NC | `KM` | CEI 3-19 | contattore con contatti 1na 1nc ausiliari |
| `contattore_1nc` | Contattore con contatti 1NC | `KM` | CEI 3-19 | contattore con contatti 1nc ausiliari |
| `contattore_2na` | Contattore con contatti 2NA | `KM` | CEI 3-19 | contattore con contatti 2na ausiliari |
| `contattore_2na_2nc` | Contattore con contatti 2NA e 2NC | `KM` | CEI 3-19 | contattore con contatti 2na 2nc |
| `contattore_2nc` | Contattore con contatti 2NC | `KM` | CEI 3-19 | contattore con contatti 2nc ausiliari |
| `contattore_3na` | Contattore con contatti 3NA | `KM` | CEI 3-19 | contattore con contatti 3na |
| `contattore_3p` | Contattore di potenza 3P | `KM` | CEI 3-19 | contattore teleruttore 3p km potenza |
| `contattore_4na` | Contattore con contatti 4NA | `KM` | CEI 3-19 | contattore con contatti 4na |
| `contattore_4nc` | Contattore con contatti 4NC | `KM` | CEI 3-19 | contattore con contatti 4nc |
| `contattore_4p` | Contattore 4P | `KM` | CEI 3-19 | contattore teleruttore 4p km |
| `contattore_ausiliario` | Contattore ausiliario | `KA` | CEI 3-19 | contattore ausiliario ka rele |
| `differenziale_2p` | Differenziale puro 2P | `Q` | CEI 3-19 · CEI 64-8 | differenziale puro rcd rccb 2p 30ma tipo a ac b |
| `differenziale_4p` | Differenziale puro 4P | `Q` | CEI 3-19 · CEI 64-8 | differenziale puro rcd rccb 4p 30ma 300ma tipo a ac b |
| `fusibile_1p` | Fusibile 1P (gG/aM) | `F` | CEI 3-19 | fusibile 1p gg am cartuccia protezione |
| `fusibile_3p` | Fusibile 3P | `F` | CEI 3-19 | fusibile 3p gg am trifase |
| `fusibile_nh` | Fusibile NH / cartuccia | `F` | CEI 3-19 · CEI 60269 | fusibile nh00 nh1 cartuccia 125a 250a 400a |
| `ims` | Interruttore di manovra sezionatore (IMS) | `Q` | CEI 3-19 | ims interruttore manovra sezionatore |
| `interruttore_automatico` | Interruttore automatico | `Q` | CEI 3-19 | interruttore automatico generico magnetotermico |
| `interruttore_con_sganciatori` | Interruttore automatico magnetotermico con relè o sganciatori | `Q` | CEI 3-19 | interruttore magnetotermico rele sganciatori |
| `interruttore_differenziale` | Interruttore differenziale | `Q` | CEI 3-19 | interruttore differenziale rcd id |
| `interruttore_estraibile` | Interruttore automatico magnetotermico estraibile | `Q` | CEI 3-19 | interruttore estraibile sganciabile carrello |
| `interruttore_estraibile_differenziale` | Interruttore automatico magnetotermico differenziale estraibile | `Q` | CEI 3-19 | interruttore estraibile differenziale carrello id |
| `interruttore_estraibile_magnetico` | Interruttore automatico magnetico estraibile | `Q` | CEI 3-19 | interruttore magnetico estraibile carrello |
| `interruttore_magnetico` | Interruttore automatico con relè magnetico | `Q` | CEI 3-19 | interruttore automatico magnetico solo relè magnetico |
| `interruttore_magnetico_differenziale` | Interruttore automatico magnetico differenziale | `Q` | CEI 3-19 | interruttore magnetico differenziale id |
| `interruttore_termico` | Interruttore automatico con relè termico | `Q` | CEI 3-19 | interruttore automatico termico solo relè termico |
| `interruttore_termico_differenziale` | Interruttore automatico con sganciatore termico differenziale | `Q` | CEI 3-19 | interruttore termico differenziale id |
| `magnetotermico_1p` | Magnetotermico 1P | `Q` | CEI 3-19 | magnetotermico automatico mcb 1p unipolare interruttore |
| `magnetotermico_1pn` | Magnetotermico 1P+N | `Q` | CEI 3-19 | magnetotermico 1p+n mcb bipolare fase neutro |
| `magnetotermico_2p` | Magnetotermico 2P | `Q` | CEI 3-19 | magnetotermico 2p mcb bipolare |
| `magnetotermico_3p` | Magnetotermico 3P | `Q` | CEI 3-19 | magnetotermico 3p mcb tripolare trifase |
| `magnetotermico_3pn` | Magnetotermico 3P+N | `Q` | CEI 3-19 | magnetotermico 3p+n mcb quadripolare trifase neutro |
| `magnetotermico_4p` | Magnetotermico 4P | `Q` | CEI 3-19 | magnetotermico 4p mcb tetrapolare |
| `mccb_3p` | Interruttore automatico scatolato 3P | `Q` | CEI 3-19 · CEI 60947-2 | mccb scatolato automatico 3p 160 250 400 630a |
| `mccb_4p` | Interruttore automatico scatolato 4P | `Q` | CEI 3-19 · CEI 60947-2 | mccb scatolato automatico 4p 160 250 400 630a |
| `mtd_1pn` | Magnetotermico differenziale 1P+N | `Q` | CEI 3-19 · CEI 64-8 | magnetotermico differenziale rcbo 1p+n 30ma tipo a ac |
| `mtd_2p` | Magnetotermico differenziale 2P | `Q` | CEI 3-19 · CEI 64-8 | magnetotermico differenziale rcbo 2p 30ma tipo a b f |
| `mtd_3pn` | Magnetotermico differenziale 3P+N | `Q` | CEI 3-19 · CEI 64-8 | magnetotermico differenziale rcbo 3p+n 30ma 300ma tipo a b |
| `mtd_4p` | Magnetotermico differenziale 4P | `Q` | CEI 3-19 · CEI 64-8 | magnetotermico differenziale rcbo 4p 30ma 300ma tipo a b |
| `protezione_motore` | Interruttore di protezione motore (MPCB) | `Q` | CEI 3-19 | protezione motore mpcb magnetotermico motore |
| `pulsante_emergenza` | Pulsante di emergenza (fungo NC) | `SB` | CEI 3-19 | pulsante emergenza fungo e-stop nc |
| `rele_differenziale` | Relè differenziale con toroide | `Id` | CEI 3-19 | rele differenziale toroide id rcd |
| `rele_mancanza_fase` | Relè mancanza fase / sequenza | `KPF` | CEI 3-19 | rele mancanza fase sequenza asimmetria |
| `rele_massima_corrente` | Dispositivo di comando relè a massima corrente (I>) | `K` | CEI 3-19 | rele massima corrente i> soglia |
| `rele_massima_tensione` | Dispositivo di comando relè a massima tensione (U>) | `KV` | CEI 3-19 | rele massima tensione u> sovratensione |
| `rele_minima_corrente` | Dispositivo di comando relè a minima corrente (I<) | `K` | CEI 3-19 | rele minima corrente i< soglia |
| `rele_minima_tensione` | Dispositivo di comando relè a minima tensione (U<) | `KV` | CEI 3-19 | rele minima tensione u< mancanza tensione |
| `rele_priorita_carichi` | Relè di priorità carichi | `KLC` | CEI 3-19 | rele priorita carichi load shedding |
| `rele_tensione` | Relè di controllo tensione | `KV` | CEI 3-19 | rele tensione minima massima controllo |
| `rele_termico` | Relè termico (sovraccarico) | `F` | CEI 3-19 | rele termico sovraccarico bimetallico f overload |
| `segnale_scatto` | Segnalatore di scatto | `S` | CEI 3-19 | segnale scatto trip indicatore |
| `sezionatore` | Sezionatore | `QS` | CEI 3-19 | sezionatore generico interruttore sezionatore |
| `sezionatore_1p` | Sezionatore 1P | `Q` | CEI 3-19 | sezionatore 1p interruttore blocco |
| `sezionatore_2p` | Sezionatore 2P | `Q` | CEI 3-19 | sezionatore 2p bipolare |
| `sezionatore_3p` | Sezionatore 3P | `Q` | CEI 3-19 | sezionatore 3p tripolare |
| `sezionatore_4p` | Sezionatore 4P | `Q` | CEI 3-19 | sezionatore 4p tetrapolare |
| `sezionatore_batteria` | Sezionatore batteria DC | `Q` | CEI 82-25 | sezionatore batteria dc accumulo |
| `sezionatore_emergenza` | Sezionatore di emergenza | `Q` | CEI 3-19 | sezionatore emergenza fungo rosso |
| `sezionatore_fusibile` | Sezionatore portafusibili 3P | `Q` | CEI 3-19 | sezionatore portafusibili fusibili 3p combinato |
| `sezionatore_rotativo` | Sezionatore rotativo | `QS` | CEI 3-19 | sezionatore rotativo rotante comando rotativo |
| `sezionatore_sotto_carico` | Sezionatore sotto carico 3P | `Q` | CEI 3-19 | sezionatore sotto carico 3p interruttore manovra |
| `sezionatore_terra` | Sezionatore di terra | `QS` | CEI 3-19 | sezionatore terra messa a terra grounding switch |
| `sgancio_libero` | Meccanismo a sgancio libero | `Q` | CEI 3-19 | meccanismo sgancio libero trip free |
| `soft_starter` | Soft starter | `U` | CEI 3-19 | soft starter avviatore progressivo |
| `spd_con_fusibile` | Gruppo SPD con fusibile | `SPD` | CEI 64-8/443 | spd fusibile gruppo scaricatore |
| `spd_dc` | Scaricatore SPD lato DC | `SPD` | CEI 82-25 · CLC/TS 51643-32 | spd dc fotovoltaico scaricatore stringa |
| `spd_tipo1` | Scaricatore SPD Tipo 1 | `F` | CEI 64-8/443 · IEC 61643 | spd tipo 1 scaricatore sovratensione fulmini |
| `spd_tipo12` | Scaricatore SPD Tipo 1+2 | `F` | CEI 64-8/443 · IEC 61643 | spd tipo 1+2 combinato scaricatore |
| `spd_tipo2` | Scaricatore SPD Tipo 2 | `F` | CEI 64-8/443 · IEC 61643 | spd tipo 2 scaricatore sovratensione |
| `spd_tipo3` | Scaricatore SPD Tipo 3 | `F` | CEI 64-8/443 · IEC 61643 | spd tipo 3 scaricatore |
| `vfd` | Variatore di velocità (VFD) | `U` | CEI 3-19 | vfd inverter motore variatore frequenza drives |

## Fotovoltaico e accumulo

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `banco_batterie` | Banco batterie / rack con BMS | `BAT` | CEI 82-25 | banco batterie rack bms accumulo |
| `batteria` | Batteria / accumulo | `BAT` | CEI 82-25 | batteria accumulo litio bess storage |
| `bms` | Battery management system (BMS) | `BMS` | CEI 82-25 | bms battery management system |
| `carico_backup` | Carichi di emergenza / backup | `QB` | CEI 0-21 | carichi backup emergenza isola |
| `combinatore_stringhe` | Combinatore di stringhe | `QS` | CEI 82-25 | combinatore stringhe string box |
| `contatore_produzione` | Contatore di produzione (M2) | `M2` | CEI 0-21 · ARERA 361/2023 | contatore produzione m2 fotovoltaico |
| `contatore_scambio` | Contatore di scambio (M1) | `M1` | CEI 0-21 | contatore scambio m1 rete enel |
| `diodo` | Diodo | `V` | CEI 3-16 | diodo blocco bypass |
| `fusibile_fotovoltaico` | Fusibile fotovoltaico (gPV) | `F` | CEI 82-25 · IEC 60269-6 | fusibile gpv fotovoltaico stringa dc 1000v 1500v |
| `interruttore_dc` | Interruttore automatico DC | `Q` | CEI 82-25 · IEC 60947-2 | interruttore automatico dc magnetotermico fotovoltaico |
| `inverter_batteria` | Inverter batteria (AC coupled) | `INV` | CEI 0-21 | inverter batteria ac coupled retrofit accumulo |
| `inverter_fv_monofase` | Inverter fotovoltaico monofase | `INV` | CEI 0-21 · CEI 82-25 | inverter fotovoltaico monofase 1~ pv |
| `inverter_fv_trifase` | Inverter fotovoltaico trifase | `INV` | CEI 0-21 · CEI 82-25 | inverter fotovoltaico trifase 3~ pv |
| `inverter_ibrido` | Inverter ibrido (FV + batteria) | `INV` | CEI 0-21 · CEI 82-25 | inverter ibrido fotovoltaico batteria accumulo |
| `modulo_fotovoltaico` | Modulo fotovoltaico | `PV` | CEI 82-25 · IEC 60364-7-712 | pannello modulo fotovoltaico pv solar |
| `ottimizzatore` | Ottimizzatore di potenza / diodo | `OPT` | CEI 82-25 | ottimizzatore potenza diodo bypass pv |
| `quadro_dc` | Quadro DC / string box | `QDC` | CEI 82-25 | quadro dc string box combinatore fotovoltaico |
| `sezionatore_dc` | Sezionatore DC | `Q` | CEI 82-25 · IEC 60947-3 | sezionatore dc fotovoltaico isolatore |
| `spi_cei021` | Protezione di interfaccia SPI (CEI 0-21) | `SPI` | CEI 0-21 | spi protezione interfaccia 27 59 81 81u cei 0-21 |
| `stringa_fotovoltaica` | Stringa / campo fotovoltaico | `PV` | CEI 82-25 · IEC TS 62548 | stringa campo fotovoltaico array pv |

## Utilizzatori e carichi

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `ascensore` | Ascensore / montacarichi | `E` | CEI 3-18 | ascensore montacarichi lift |
| `caldaia` | Caldaia / scaldabagno | `B` | CEI 3-23 | caldaia scaldabagno boiler |
| `cancello` | Cancello automatico | `M` | CEI 3-18 | cancello automatico gate motore |
| `carico_generico` | Carico generico | `R` | CEI 3-15 | carico generico utilizzatore |
| `compressore` | Compressore | `M` | CEI 3-18 | compressore aria |
| `condizionatore` | Condizionatore / split | `AC` | CEI 3-23 | condizionatore split aria condizionata clima |
| `fancoil` | Fancoil / ventilconvettore | `FC` | CEI 3-18 | fancoil ventilconvettore |
| `faro` | Faro / proiettore | `L` | CEI 3-20 | faro proiettore spot led |
| `forno` | Forno | `FN` | CEI 3-23 | forno elettrico |
| `insegna_uscita` | Insegna di uscita / exit | `LE` | CEI 3-20 | insegna uscita exit segnale |
| `lampada` | Lampada / punto luce | `L` | CEI 3-20 · CEI 3-23 | lampada luce punto luce plafone |
| `lampada_emergenza` | Lampada di emergenza | `LE` | CEI 3-20 · CEI 64-8 | lampada emergenza illuminazione sicurezza |
| `lampada_parete` | Lampada a parete / applique | `L` | CEI 3-20 | lampada parete applique |
| `lavatrice` | Lavatrice / lavastoviglie | `LV` | CEI 3-23 | lavatrice lavastoviglie lavaggio |
| `motore_freno` | Motore con freno | `M` | CEI 3-18 | motore freno brake |
| `motore_monofase` | Motore monofase | `M` | CEI 3-18 | motore monofase 1~ m |
| `motore_trifase` | Motore trifase | `M` | CEI 3-18 | motore trifase 3~ m asincrono |
| `piano_cottura` | Piano cottura | `PC` | CEI 3-23 | piano cottura induzione cucina |
| `plafoniera` | Plafoniera / pannello LED | `L` | CEI 3-20 | plafoniera pannello led illuminazione |
| `pompa` | Pompa | `M` | CEI 3-18 | pompa circolatore |
| `pompa_calore` | Pompa di calore | `PDC` | CEI 3-18 | pompa calore pdc heat pump |
| `presa_10a` | Presa 2P+T 10A | `P` | CEI 3-23 | presa 10a 2p+t civile |
| `presa_16a` | Presa 2P+T 16A | `P` | CEI 3-23 | presa 16a 2p+t civile |
| `presa_3pnt` | Presa industriale 3P+N+T 16/32A | `P` | CEI 3-23 | presa industriale cee 3p+n+t 16a 32a trifase |
| `presa_3pt` | Presa industriale 3P+T 16/32A | `P` | CEI 3-23 | presa industriale cee 3p+t 16a 32a trifase |
| `presa_bipasso` | Presa bipasso 10/16A | `P` | CEI 3-23 | presa bipasso 10 16 civile |
| `presa_cee63` | Presa industriale CEE 63A | `P` | CEI 3-23 | presa cee 63a industriale |
| `presa_con_pe` | Presa con contatto di protezione (2P+T) | `P` | CEI 3-23 | presa contatto protezione 2p+t pe terra |
| `presa_dati` | Presa dati RJ45 | `P` | CEI 3-23 | presa dati rete rj45 edp |
| `presa_interbloccata` | Presa interbloccata con sezionatore | `P` | CEI 3-23 | presa interbloccata sezionatore sicurezza |
| `presa_interbloccata_tripolare` | Presa interbloccata tripolare | `P` | CEI 3-23 | presa interbloccata tripolare 3p+t |
| `presa_schuko` | Presa Schuko | `P` | CEI 3-23 | presa schuko cee 7/4 |
| `presa_telefono` | Presa telefonica | `P` | CEI 3-23 | presa telefonica rj11 |
| `presa_tv` | Presa antenna TV | `P` | CEI 3-23 | presa antenna tv coassiale |
| `presa_usb` | Presa USB | `P` | CEI 3-23 | presa usb ricarica |
| `resistenza` | Resistenza / stufa | `E` | CEI 3-16 | resistenza stufa riscaldamento |
| `segnapasso` | Lampada segnapasso | `L` | CEI 3-23 | segnapasso lampada passo |
| `striscia_led` | Striscia LED | `L` | CEI 3-20 | striscia led led strip |
| `uta` | Unità trattamento aria (UTA) | `UTA` | CEI 3-18 | uta unita trattamento aria ahU |
| `ventilatore` | Ventilatore | `M` | CEI 3-18 | ventilatore fan estrazione |
| `wallbox` | Wallbox / colonnina ricarica EV | `EV` | CEI 64-8 · IEC 61851 | wallbox colonnina ricarica auto elettrica ev |

## Comandi civili

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `apriporta` | Apriporta elettrico | `Y` | CEI 3-23 | apriporta serratura elettrica |
| `campanello` | Campanello | `H` | CEI 3-20 | campanello bell |
| `chiave` | Chiave (interruttore a chiave) | `S` | CEI 3-19 | chiave interruttore a chiave key switch |
| `citofono` | Citofono | `C` | CEI 3-23 | citofono audio |
| `deviatore` | Deviatore | `S` | CEI 3-19 · CEI 3-23 | deviatore due vie 2 punti luce |
| `dimmer` | Dimmer / regolatore luce | `S` | CEI 3-19 | dimmer regolatore luminosita |
| `fotocellula` | Fotocellula / sensore luminosità | `S` | CEI 3-19 | fotocellula luminosita lux |
| `interruttore_bipolare` | Interruttore bipolare | `S` | CEI 3-19 · CEI 3-23 | interruttore bipolare fase neutro |
| `interruttore_crepuscolare` | Interruttore crepuscolare | `S` | CEI 3-19 | crepuscolare fotocellula luce |
| `interruttore_unipolare` | Interruttore unipolare | `S` | CEI 3-19 · CEI 3-23 | interruttore unipolare luce 1 via |
| `invertitore` | Invertitore | `S` | CEI 3-19 · CEI 3-23 | invertitore quattro vie 3 punti luce |
| `pulsante_con_spia` | Pulsante con spia | `SB` | CEI 3-20 | pulsante spia luminoso |
| `pulsante_na` | Pulsante NA | `SB` | CEI 3-19 · CEI 3-23 | pulsante na normalmente aperto campanello |
| `pulsante_nc` | Pulsante NC | `SB` | CEI 3-19 | pulsante nc normalmente chiuso |
| `pulsantiera` | Pulsantiera | `SB` | CEI 3-23 | pulsantiera pulsanti |
| `rele` | Relè / relè ausiliario | `K` | CEI 3-19 | rele ausiliario k |
| `rele_passo_passo` | Relè passo-passo | `K` | CEI 3-19 | rele passo passo step relay |
| `ronzatore` | Ronzatore / cicalino | `H` | CEI 3-20 | ronzatore cicalino buzzer |
| `sensore_movimento` | Sensore di movimento (PIR) | `S` | CEI 3-19 | sensore movimento pir presenza |
| `temporizzatore` | Temporizzatore | `KT` | CEI 3-19 | temporizzatore timer |
| `termostato` | Termostato ambiente | `T` | CEI 3-19 | termostato ambiente temperatura |
| `trasformatore_campanelli` | Trasformatore campanelli | `T` | CEI 3-18 | trasformatore campanelli 230 12v |
| `valvola_termostatica` | Valvola termostatica / zona | `Y` | CEI 3-19 | valvola termostatica zona riscaldamento |
| `videocitofono` | Videocitofono | `C` | CEI 3-23 | videocitofono video |

## Impianti e strutture

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `barra_terra` | Barra di terra (collettore PE) | `PE` | CEI 3-15 · CEI 64-8 | barra terra collettore pe equipotenziale |
| `canalina` | Canalina / tubo protettivo | `C` | CEI 3-23 | canalina tubo corrugato passaggio cavi |
| `cassetta_derivazione` | Cassetta di derivazione | `X` | CEI 3-23 | cassetta derivazione scatola giunzione |
| `cavo_interrato` | Cavo interrato | `CI` | CEI 3-15 | cavo interrato scavo posa |
| `collegamento_terra` | Collegamento di terra / PE | `PE` | CEI 3-15 | terra pe collegamento messa terra |
| `dispersore_terra` | Dispersore di terra | `RT` | CEI 3-15 · CEI 64-8 | dispersore terra picchetto palina |
| `estraibile` | Simbolo di estraibile | `Q` | CEI 3-19 | estraibile carrello sfilabile apparecchio |
| `linea_aerea` | Linea elettrica aerea | `LA` | CEI 3-15 | linea aerea palo conduttore |
| `nodo_equipotenziale` | Nodo equipotenziale principale | `EQ` | CEI 64-8 | nodo equipotenziale eq |
| `passerella` | Passerella portacavi | `CP` | CEI 3-23 | passerella portacavi cable tray |
| `pozzetto` | Pozzetto / camera di ispezione | `PZ` | CEI 3-23 | pozzetto ispezione terra |
| `quadro_elettrico` | Quadro elettrico | `Q` | CEI 3-23 | quadro elettrico centralino distribuzione |
| `quadro_macchina` | Quadro a bordo macchina | `QM` | CEI 3-23 | quadro macchina bordo qm |
| `quadro_principale` | Quadro principale / generale | `QG` | CEI 3-23 | quadro principale generale qg |
| `scatola_incasso` | Scatola da incasso | `X` | CEI 3-23 | scatola incasso 503 504 |
| `scatola_parete` | Scatola da parete | `X` | CEI 3-23 | scatola parete |
| `sottoquadro` | Sottoquadro / quadro di piano | `QS` | CEI 3-23 | sottoquadro quadro piano distribuzione |
| `terra_protezione` | Terra di protezione (PE) | `PE` | CEI 3-15 · CEI 64-8 | terra protezione pe massa circuito |

## Rivelazione e sicurezza

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `altoparlante` | Altoparlante / diffusione sonora | `LS` | CEI 3-23 | altoparlante diffusione sonora speaker |
| `centrale_antifurto` | Centrale antifurto | `CE` | CEI 3-23 | centrale antifurto allarme intrusione |
| `centrale_antincendio` | Centrale antincendio | `CE` | CEI 3-23 · UNI 9795 | centrale antincendio rivelazione incendi |
| `contatto_magnetico` | Contatto magnetico porta/finestra | `B` | CEI 3-23 | contatto magnetico porta finestra antifurto |
| `controllo_accessi` | Controllo accessi / badge | `CA` | CEI 3-23 | controllo accessi badge lettore |
| `diffusore` | Diffusore sonoro / megafono | `LS` | CEI 3-23 | diffusore megafono evacuazione |
| `pulsante_allarme` | Pulsante di allarme | `SB` | CEI 3-23 | pulsante allarme manuale incendio |
| `pulsante_evacuazione` | Pulsante evacuazione | `SB` | CEI 3-23 | pulsante evacuazione allarme |
| `rilevatore_allagamento` | Rilevatore allagamento | `WD` | CEI 3-23 | rilevatore allagamento acqua perdita |
| `rilevatore_calore` | Rilevatore di calore | `SD` | CEI 3-23 · UNI 9795 | rilevatore calore incendio heat |
| `rilevatore_fumo` | Rilevatore di fumo | `SD` | CEI 3-23 · UNI 9795 | rilevatore fumo incendio smoke |
| `rilevatore_gas` | Rilevatore di gas | `GD` | CEI 3-23 | rilevatore gas metano gpl |
| `sensore_volumetrico` | Sensore volumetrico / perimetrale | `B` | CEI 3-23 | sensore volumetrico perimetrale allarme |
| `sirena` | Sirena / segnalatore ottico-acustico | `HA` | CEI 3-20 | sirena segnalatore allarme |
| `tastiera` | Tastiera / lettore | `KA` | CEI 3-23 | tastiera lettore codice |
| `telecamera` | Telecamera TVCC | `TVCC` | CEI 3-23 | telecamera tvcc videosorveglianza |

## Automazione industriale

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `accoppiatore_knx` | Accoppiatore KNX / linea bus | `A` | CEI 3-38 | accoppiatore knx linea bus accoppiatore |
| `alimentatore_knx` | Alimentatore bus KNX | `A` | CEI 3-38 | alimentatore knx bus 30v dc edificio |
| `attuatore_rotativo` | Attuatore che si aziona ruotando | `S` | CEI 3-19 | attuatore rotativo rotazione comando |
| `bobina_comando` | Bobina o dispositivo di comando | `Y` | CEI 3-19 | bobina comando dispositivo comando relay coil |
| `bobina_contattore` | Bobina contattore | `KM` | CEI 3-19 | bobina contattore km |
| `bobina_rele` | Bobina relè | `K` | CEI 3-19 | bobina rele k |
| `bus_campo` | Bus di campo / rete | `BUS` | CEI 3-35 | bus campo profibus modbus ethernet rete |
| `comando_motorizzato` | Comando motorizzato | `M` | CEI 3-19 | comando motorizzato motore attuatore sezionatore |
| `contatti_ausiliari_1na_1nc` | Contatti ausiliari 1NA e 1NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 1na 1nc |
| `contatti_ausiliari_1na_2nc` | Contatti ausiliari 1NA e 2NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 1na 2nc |
| `contatti_ausiliari_1sc_1na` | Contatti ausiliari 1SC e 1NA | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 1sc 1na |
| `contatti_ausiliari_1sc_1na_1nc` | Contatti ausiliari 1SC, 1NA e 1NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 1sc 1na 1nc |
| `contatti_ausiliari_2na` | Contatti ausiliari 2NA | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 2na |
| `contatti_ausiliari_2na_1nc` | Contatti ausiliari 2NA e 1NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 2na 1nc |
| `contatti_ausiliari_2na_2nc` | Contatti ausiliari 2NA e 2NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 2na 2nc |
| `contatti_ausiliari_2nc` | Contatti ausiliari 2NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 2nc |
| `contatti_ausiliari_2sc` | Contatti ausiliari 2SC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 2sc scambio |
| `contatti_ausiliari_3na` | Contatti ausiliari 3NA | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 3na |
| `contatti_ausiliari_3na_1nc` | Contatti ausiliari 3NA e 1NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 3na 1nc |
| `contatti_ausiliari_3nc` | Contatti ausiliari 3NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 3nc |
| `contatti_ausiliari_4na` | Contatti ausiliari 4NA | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 4na |
| `contatti_ausiliari_4na_4nc` | Contatti ausiliari 4NA e 4NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 4na 4nc |
| `contatti_ausiliari_4nc` | Contatti ausiliari 4NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 4nc |
| `contatti_ausiliari_8na` | Contatti ausiliari 8NA | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 8na |
| `contatti_ausiliari_8na_8nc` | Contatti ausiliari 8NA e 8NC | `KA` | CEI 3-19 · CEI 3-39 | contatti ausiliari 8na 8nc |
| `contatto_cambio` | Contatto di commutazione (SPDT) | `KA` | CEI 3-19 | contatto cambio deviatore spdt |
| `contatto_na` | Contatto NA | `KA` | CEI 3-19 · CEI 3-38 | contatto na normalmente aperto ausiliario |
| `contatto_nc` | Contatto NC | `KA` | CEI 3-19 · CEI 3-38 | contatto nc normalmente chiuso ausiliario |
| `elettrovalvola` | Elettrovalvola | `YV` | CEI 3-19 | elettrovalvola solenoide yv |
| `encoder` | Encoder | `B` | CEI 3-20 | encoder trasduttore posizione |
| `fine_corsa` | Fine corsa / interruttore di posizione | `SQ` | CEI 3-19 | fine corsa posizione limit switch sq |
| `flussostato` | Flussostato | `SF` | CEI 3-19 | flussostato portata flusso sf |
| `galleggiante` | Galleggiante / livello | `SL` | CEI 3-19 | galleggiante livello sl |
| `gateway_dali` | Gateway DALI | `A` | CEI 3-38 | gateway dali illuminazione bus |
| `gateway_knx` | Gateway KNX | `A` | CEI 3-38 | gateway knx supervisione edificio |
| `hmi` | Pannello operatore HMI | `HMI` | CEI 3-38 | hmi pannello operatore touch screen |
| `interruttore_orario` | Interruttore orario | `S` | CEI 3-19 | interruttore orario timer clock programmatore |
| `modulo_io` | Modulo I/O remoto | `IO` | CEI 3-38 | modulo io remoto ingressi uscite |
| `plc` | PLC / controllore | `PLC` | CEI 3-38 | plc controllore programmabile automazione |
| `pressostato` | Pressostato | `SP` | CEI 3-19 | pressostato pressione sp |
| `rele_aggancio_meccanico` | Bobina relè ad aggancio meccanico | `K` | CEI 3-19 | bobina rele aggancio meccanico latch |
| `rele_orologio` | Bobina relè ad orologio | `KT` | CEI 3-19 | bobina rele orologio clock timer |
| `rele_rimanenza` | Bobina relè a rimanenza | `K` | CEI 3-19 | bobina rele rimanenza memoria magnetic latch |
| `rele_temporizzato` | Relè temporizzato (on/off delay) | `KT` | CEI 3-19 | rele temporizzato timer ritardo kt |
| `resistenza_riscaldante` | Resistenza riscaldante | `E` | CEI 3-16 | resistenza riscaldante heater |
| `selettore_2pos` | Selettore 2 posizioni | `SA` | CEI 3-19 | selettore 2 posizioni 0 1 |
| `selettore_3pos` | Selettore 3 posizioni | `SA` | CEI 3-19 | selettore 3 posizioni 0 auto manuale |
| `sensore_pt100` | Sensore temperatura PT100 | `TT` | CEI 3-20 | pt100 temperatura tt |
| `serranda_motorizzata` | Serranda motorizzata | `M` | CEI 3-19 | serranda motorizzata damper |
| `servomotore` | Servomotore / azionamento | `M` | CEI 3-18 | servomotore servo azionamento |
| `trasduttore_livello` | Trasduttore di livello | `LT` | CEI 3-20 | trasduttore livello lt |
| `trasduttore_portata` | Trasduttore di portata | `FT` | CEI 3-20 | trasduttore portata ft |
| `trasduttore_pressione` | Trasduttore di pressione | `PT` | CEI 3-20 | trasduttore pressione pt |

## Terra, connessioni e schema

| Id stabile | Nome | Prefisso | Riferimento | Parole chiave |
|---|---|---|---|---|
| `classe_ii` | Componente o apparecchio di classe II | `X` | CEI 64-8 | classe ii doppio isolamento componente |
| `conduttura_trifase` | Conduttura trifase con conduttore di neutro | `W` | CEI 3-15 | conduttura trifase neutro tre fasi n cavo |
| `connettore` | Connettore / presa volante | `X` | CEI 3-15 | connettore spina presa volante |
| `etichetta_funzionale` | Blocco funzione / nota | `F` | CEI 3-35 | blocco funzione nota |
| `giunzione` | Punto di connessione / nodo | `J` | CEI 3-15 | giunzione nodo connessione dot |
| `morsettiera` | Morsettiera | `X` | CEI 3-15 | morsettiera blocco terminal block |
| `morsetto` | Morsetto | `X` | CEI 3-15 | morsetto terminal terminale |
| `punto_misura` | Punto di misura / test | `TP` | CEI 3-15 | punto misura test point tp |
| `riferimento_pagina` | Riferimento ad altra pagina | `R` | CEI 3-15 · CEI 3-36 | riferimento pagina proseguimento off-page |
