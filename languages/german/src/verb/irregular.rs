//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`participle_past`, `amtsgehandelt- like kassieren`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 452 stems, 4,313 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abandonnieren	0	abandonniere	1	abandonnieren	2	abandonnierst	3	abandonniert	4	abandonniert	5	abandonnieren	6	abandonnierte	7	abandonnierten	8	abandonniertest	9	abandonniertet	10	abandonnierte	11	abandonnierten	12	abandonniere	13	abandonnieren	14	abandonnierest	15	abandonnieret	16	abandonniere	17	abandonnieren	18	abandonnierte	19	abandonnierten	20	abandonniertest	21	abandonniertet	22	abandonnierte	23	abandonnierten	48	abandonnier	49	abandonniert
abbeeren	51	abzubeeren
abbehalten	51	abzubehalten
abbekommen	51	abzubekommen
abberufen	51	abzuberufen
abbestellen	51	abzubestellen
abbezahlen	51	abzubezahlen
abdestillieren	51	abzudestillieren
aberkennen	51	abzuerkennen
aberziehen	51	abzuerziehen
abgewinnen	51	abzugewinnen
abgewöhnen	51	abzugewöhnen
abgleiten	6	gleitete ab	7	gleiteten ab	8	gleitetest ab	9	gleitetet ab	10	gleitete ab	11	gleiteten ab	18	gleitete ab	19	gleiteten ab	20	gleitetest ab	21	gleitetet ab	22	gleitete ab	23	gleiteten ab	30	abgleitete	31	abgleiteten	32	abgleitetest	33	abgleitetet	34	abgleitete	35	abgleiteten	42	abgleitete	43	abgleiteten	44	abgleitetest	45	abgleitetet	46	abgleitete	47	abgleiteten	53	abgegleitet
abkommandieren	51	abzukommandieren
abreichern	51	abzureichern	53	abgereichert
abreisen	51	abzureisen	53	abgereist
abschaffen	6	schaffte ab	7	schafften ab	8	schafftest ab	9	schafftet ab	10	schaffte ab	11	schafften ab	18	schaffte ab	19	schafften ab	20	schafftest ab	21	schafftet ab	22	schaffte ab	23	schafften ab	30	abschaffte	31	abschafften	32	abschafftest	33	abschafftet	34	abschaffte	35	abschafften	42	abschaffte	43	abschafften	44	abschafftest	45	abschafftet	46	abschaffte	47	abschafften	53	abgeschafft
abscheren	2	schierst ab	4	schiert ab	26	abschierst	28	abschiert	48	schier ab
abschreiten	7	schritten ab	8	schrittest ab	9	schrittet ab	11	schritten ab	19	schritten ab	23	schritten ab	32	abschrittest	33	abschrittet
abspacen	53	abgespaced
abstimmen	6	stimme ab	7	stimmen ab	8	stimmest ab	9	stimmet ab	10	stimme ab	11	stimmen ab	18	stimme ab	19	stimmen ab	20	stimmest ab	21	stimmet ab	22	stimme ab	23	stimmen ab	30	abstimme	31	abstimmen	32	abstimmest	33	abstimmet	34	abstimme	35	abstimmen	42	abstimme	43	abstimmen	44	abstimmest	45	abstimmet	46	abstimme	47	abstimmen
abverlangen	51	abzuverlangen
achtgeben	2	gibst acht	4	gibt acht	6	gab acht	7	gaben acht	8	gabst acht	9	gabt acht	10	gab acht	11	gaben acht	18	gäbe acht	19	gäben acht	20	gäbest acht	21	gäbet acht	22	gäbe acht	23	gäben acht	48	gib acht	53	achtgegeben
akklimatisieren	24	mich akklimatisiere	25	uns akklimatisieren	26	dich akklimatisierst	27	euch akklimatisiert	28	sich akklimatisiert	29	sich akklimatisieren	30	mich akklimatisierte	31	uns akklimatisierten	32	dich akklimatisiertest	33	euch akklimatisiertet	34	sich akklimatisierte	35	sich akklimatisierten	36	mich akklimatisiere	37	uns akklimatisieren	38	dich akklimatisierest	39	euch akklimatisieret	40	sich akklimatisiere	41	sich akklimatisieren	42	mich akklimatisierte	43	uns akklimatisierten	44	dich akklimatisiertest	45	euch akklimatisiertet	46	sich akklimatisierte	47	sich akklimatisierten	51	sich zu akklimatisieren
alleinlassen	53	alleingelassen
amtshandeln	participle_past	amtsgehandelt- like kassieren	sg	amtshandle- like sein	subj2	e- like machen	verb_pres_1_pl	amtshandeln- like machen	verb_pret	e- like machen	verb_pret_3_sg	amtshandeln- like machen	verb_subj2	e- like machen	8	st	9	t	31	en	32	st	33	t	35	en
anbehalten	51	anzubehalten
anbelangen	51	anzubelangen
anberaumen	51	anzuberaumen
anbetreffen	51	anzubetreffen
andetschen	51	anzudetschen	53	angedetscht
anerkennen	51	anzuerkennen
anerziehen	51	anzuerziehen
anfechten	2	fichtst an	26	anfichtst	48	ficht an
angehören	51	anzugehören
angelangen	51	anzugelangen
angeloben	51	anzugeloben
angewöhnen	51	anzugewöhnen
anhauen	53	angehaut
ankohlen	51	anzukohlen	53	angekohlt
anlesen	2	lest an	4	lest an	6	leste an	7	lesten an	8	lestest an	9	lestet an	10	leste an	11	lesten an	18	leste an	19	lesten an	20	lestest an	21	lestet an	22	leste an	23	lesten an	26	anlest	28	anlest	30	anleste	31	anlesten	32	anlestest	33	anlestet	34	anleste	35	anlesten	42	anleste	43	anlesten	44	anlestest	45	anlestet	46	anleste	47	anlesten	48	les an	53	angelest
anreichern	51	anzureichern	53	angereichert
anreisen	51	anzureisen	53	angereist
anschaffen	6	schaffte an	7	schafften an	8	schafftest an	9	schafftet an	10	schaffte an	11	schafften an	18	schaffte an	19	schafften an	20	schafftest an	21	schafftet an	22	schaffte an	23	schafften an	30	anschaffte	31	anschafften	32	anschafftest	33	anschafftet	34	anschaffte	35	anschafften	42	anschaffte	43	anschafften	44	anschafftest	45	anschafftet	46	anschaffte	47	anschafften	53	angeschafft
anstechen	53	anangestochen
anvertrauen	51	anzuvertrauen
anwenden	6	wandte an	7	wandten an	8	wandtest an	9	wandtet an	10	wandte an	11	wandten an	18	wandte an	19	wandten an	20	wandtest an	21	wandtet an	22	wandte an	23	wandten an	30	anwandte	31	anwandten	32	anwandtest	33	anwandtet	34	anwandte	35	anwandten	42	anwandte	43	anwandten	44	anwandtest	45	anwandtet	46	anwandte	47	anwandten	53	angewandt
anwidern	53	angewidert
arschkriechen	53	arschgekrochen
aufbehalten	51	aufzubehalten
aufbekommen	51	aufzubekommen
aufbraten	2	bräst auf	26	aufbräst
aufbrauchen	7	brauchten auf	8	brauchtest auf	9	brauchtet auf	11	brauchten auf	18	brauchte auf	19	brauchten auf	20	brauchtest auf	21	brauchtet auf	22	brauchte auf	23	brauchten auf	42	aufbrauchte	43	aufbrauchten	44	aufbrauchtest	45	aufbrauchtet	46	aufbrauchte	47	aufbrauchten
aufdatieren	51	aufzudatieren
auferlegen	51	aufzuerlegen
auferstehen	51	aufzuerstehen
auferziehen	51	aufzuerziehen
aufgeilen	51	aufzugeilen	53	aufgegeilt
aufhängen	6	hängte auf	7	hängten auf	8	hängtest auf	9	hängtet auf	10	hängte auf	11	hängten auf	18	hängte auf	19	hängten auf	20	hängtest auf	21	hängtet auf	22	hängte auf	23	hängten auf	30	aufhängte	31	aufhängten	32	aufhängtest	33	aufhängtet	34	aufhängte	35	aufhängten	42	aufhängte	43	aufhängten	44	aufhängtest	45	aufhängtet	46	aufhängte	47	aufhängten	53	aufgehängt
aufrechterhalten	0	erhalte aufrecht	1	erhalten aufrecht	2	erhältst aufrecht	3	erhaltet aufrecht	4	erhält aufrecht	9	erhieltet aufrecht	12	erhalte aufrecht	13	erhalten aufrecht	14	erhaltest aufrecht	17	erhalten aufrecht	18	erhielte aufrecht	20	erhieltest aufrecht	25	aufrechterhalten	26	aufrechterhältst	29	aufrechterhalten	37	aufrechterhalten	41	aufrechterhalten	48	erhalt aufrecht	51	aufrechtzuerhalten
aufsaugen	6	saugte auf	7	saugten auf	8	saugtest auf	9	saugtet auf	10	saugte auf	11	saugten auf	18	saugte auf	19	saugten auf	20	saugtest auf	21	saugtet auf	22	saugte auf	23	saugten auf	42	aufsaugte	43	aufsaugten	44	aufsaugtest	45	aufsaugtet	46	aufsaugte	47	aufsaugten
aufwaschen	2	waschst auf	4	wascht auf	6	waschte auf	7	waschten auf	8	waschtest auf	9	waschtet auf	10	waschte auf	11	waschten auf	18	waschte auf	19	waschten auf	20	waschtest auf	21	waschtet auf	22	waschte auf	23	waschten auf	26	aufwaschst	28	aufwascht	30	aufwaschte	31	aufwaschten	32	aufwaschtest	33	aufwaschtet	34	aufwaschte	35	aufwaschten	42	aufwaschte	43	aufwaschten	44	aufwaschtest	45	aufwaschtet	46	aufwaschte	47	aufwaschten	53	aufgewascht
aufweichen	6	weichte auf	7	weichten auf	8	weichtest auf	9	weichtet auf	10	weichte auf	11	weichten auf	18	weichte auf	19	weichten auf	20	weichtest auf	21	weichtet auf	22	weichte auf	23	weichten auf	30	aufweichte	31	aufweichten	32	aufweichtest	33	aufweichtet	34	aufweichte	35	aufweichten	42	aufweichte	43	aufweichten	44	aufweichtest	45	aufweichtet	46	aufweichte	47	aufweichten	53	aufgeweicht
aufwenden	6	wandte auf	7	wandten auf	8	wandtest auf	9	wandtet auf	10	wandte auf	11	wandten auf	18	wandte auf	19	wandten auf	20	wandtest auf	21	wandtet auf	22	wandte auf	23	wandten auf	30	aufwandte	31	aufwandten	32	aufwandtest	33	aufwandtet	34	aufwandte	35	aufwandten	42	aufwandte	43	aufwandten	44	aufwandtest	45	aufwandtet	46	aufwandte	47	aufwandten	53	aufgewandt
ausbedingen	6	bedang aus	7	bedangen aus	8	bedangst aus	9	bedangt aus	10	bedang aus	11	bedangen aus	18	bedänge aus	19	bedängen aus	20	bedängest aus	21	bedänget aus	22	bedänge aus	23	bedängen aus	30	ausbedang	31	ausbedangen	32	ausbedangst	33	ausbedangt	34	ausbedang	35	ausbedangen	42	ausbedänge	43	ausbedängen	44	ausbedängest	45	ausbedänget	46	ausbedänge	47	ausbedängen	53	ausbedungen
ausbeinen	0	beine aus	1	beinen aus	2	beinst aus	3	beint aus	4	beint aus	5	beinen aus	6	beinte aus	7	beinten aus	8	beintest aus	9	beintet aus	10	beinte aus	11	beinten aus	12	beine aus	13	beinen aus	14	beinest aus	15	beinet aus	16	beine aus	17	beinen aus	18	beinte aus	19	beinten aus	20	beintest aus	21	beintet aus	22	beinte aus	23	beinten aus	25	ausbeinen	29	ausbeinen	37	ausbeinen	41	ausbeinen	48	bein aus	49	beint aus	51	auszubeinen	53	ausgebeint
ausbleichen	6	blich aus	7	blichen aus	8	blichst aus	9	blicht aus	10	blich aus	11	blichen aus	18	bliche aus	19	blichen aus	20	blichest aus	21	blichet aus	22	bliche aus	23	blichen aus	30	ausblich	31	ausblichen	32	ausblichst	33	ausblicht	34	ausblich	35	ausblichen	42	ausbliche	43	ausblichen	44	ausblichest	45	ausblichet	46	ausbliche	47	ausblichen	53	ausgeblichen
auserlesen	51	auszuerlesen
ausfechten	2	fichtst aus	26	ausfichtst	48	ficht aus
aushauen	53	ausgehaut
ausrangieren	51	auszurangieren
ausreisen	51	auszureisen	53	ausgereist
ausscheren	6	scherte aus	7	scherten aus	8	schertest aus	9	schertet aus	10	scherte aus	11	scherten aus	18	scherte aus	19	scherten aus	20	schertest aus	21	schertet aus	22	scherte aus	23	scherten aus	30	ausscherte	31	ausscherten	32	ausschertest	33	ausschertet	34	ausscherte	35	ausscherten	42	ausscherte	43	ausscherten	44	ausschertest	45	ausschertet	46	ausscherte	47	ausscherten	53	ausgeschert
aussenden	6	sandte aus	7	sandten aus	8	sandtest aus	9	sandtet aus	10	sandte aus	11	sandten aus	18	sandte aus	19	sandten aus	20	sandtest aus	21	sandtet aus	22	sandte aus	23	sandten aus	30	aussandte	31	aussandten	32	aussandtest	33	aussandtet	34	aussandte	35	aussandten	42	aussandte	43	aussandten	44	aussandtest	45	aussandtet	46	aussandte	47	aussandten	53	ausgesandt
ausufern	0	ufre aus	13	ufern aus	17	ufern aus	24	ausufre	37	ausufern	41	ausufern	48	ufre aus
ausverkaufen	51	auszuverkaufen
autostoppen	participle_past	autogestoppt- like kassieren	pl	stoppt auto- like sein	verb_pres_1_pl	stoppen auto- like machen	0	stoppe auto	2	stoppst auto	7	stoppten auto	8	stopptest auto	12	stoppe auto	14	stoppest auto	15	stoppet auto	20	stopptest auto	25	autostoppen	29	autostoppen	37	autostoppen	41	autostoppen	48	stopp auto	51	autozustoppen
backen	participle_past	backen- like machen
bauchreden	53	bauchgeredet
beabsichtigen	0	beabsichtige	1	beabsichtigen	2	beabsichtigst	3	beabsichtigt	4	beabsichtigt	5	beabsichtigen	6	beabsichtigte	7	beabsichtigten	8	beabsichtigtest	9	beabsichtigtet	10	beabsichtigte	11	beabsichtigten	12	beabsichtige	13	beabsichtigen	14	beabsichtigest	15	beabsichtiget	16	beabsichtige	17	beabsichtigen	18	beabsichtigte	19	beabsichtigten	20	beabsichtigtest	21	beabsichtigtet	22	beabsichtigte	23	beabsichtigten	48	beabsichtig	49	beabsichtigt	53	beabsichtigt
beanspruchen	0	beanspruche	1	beanspruchen	2	beanspruchst	3	beansprucht	4	beansprucht	5	beanspruchen	6	beanspruchte	7	beanspruchten	8	beanspruchtest	9	beanspruchtet	10	beanspruchte	11	beanspruchten	12	beanspruche	13	beanspruchen	14	beanspruchest	15	beanspruchet	16	beanspruche	17	beanspruchen	18	beanspruchte	19	beanspruchten	20	beanspruchtest	21	beanspruchtet	22	beanspruchte	23	beanspruchten	48	beanspruch	49	beansprucht	53	beansprucht
beanstanden	0	beanstande	1	beanstanden	2	beanstandest	3	beanstandet	4	beanstandet	5	beanstanden	6	beanstandete	7	beanstandeten	8	beanstandetest	9	beanstandetet	10	beanstandete	11	beanstandeten	12	beanstande	13	beanstanden	14	beanstandest	15	beanstandet	16	beanstande	17	beanstanden	18	beanstandete	19	beanstandeten	20	beanstandetest	21	beanstandetet	22	beanstandete	23	beanstandeten	48	beanstand	49	beanstandet	53	beanstandet
beaufsichtigen	0	beaufsichtige	1	beaufsichtigen	2	beaufsichtigst	3	beaufsichtigt	4	beaufsichtigt	5	beaufsichtigen	6	beaufsichtigte	7	beaufsichtigten	8	beaufsichtigtest	9	beaufsichtigtet	10	beaufsichtigte	11	beaufsichtigten	12	beaufsichtige	13	beaufsichtigen	14	beaufsichtigest	15	beaufsichtiget	16	beaufsichtige	17	beaufsichtigen	18	beaufsichtigte	19	beaufsichtigten	20	beaufsichtigtest	21	beaufsichtigtet	22	beaufsichtigte	23	beaufsichtigten	48	beaufsichtig	49	beaufsichtigt	53	beaufsichtigt
beeinflussen	0	beeinflusse	1	beeinflussen	2	beeinflusst	3	beeinflusst	4	beeinflusst	5	beeinflussen	6	beeinflusste	7	beeinflussten	8	beeinflusstest	9	beeinflusstet	10	beeinflusste	11	beeinflussten	12	beeinflusse	13	beeinflussen	14	beeinflussest	15	beeinflusset	16	beeinflusse	17	beeinflussen	18	beeinflusste	19	beeinflussten	20	beeinflusstest	21	beeinflusstet	22	beeinflusste	23	beeinflussten	48	beeinfluss	49	beeinflusst	53	beeinflusst
beeinspruchen	0	beeinspruche	1	beeinspruchen	2	beeinspruchst	3	beeinsprucht	4	beeinsprucht	5	beeinspruchen	6	beeinspruchte	7	beeinspruchten	8	beeinspruchtest	9	beeinspruchtet	10	beeinspruchte	11	beeinspruchten	12	beeinspruche	13	beeinspruchen	14	beeinspruchest	15	beeinspruchet	16	beeinspruche	17	beeinspruchen	18	beeinspruchte	19	beeinspruchten	20	beeinspruchtest	21	beeinspruchtet	22	beeinspruchte	23	beeinspruchten	48	beeinspruch	49	beeinsprucht	53	beeinsprucht
befehlen	53	befohlen
befehligen	0	befehlige	1	befehligen	2	befehligst	3	befehligt	4	befehligt	5	befehligen	6	befehligte	7	befehligten	8	befehligtest	9	befehligtet	10	befehligte	11	befehligten	12	befehlige	13	befehligen	14	befehligest	15	befehliget	16	befehlige	17	befehligen	18	befehligte	19	befehligten	20	befehligtest	21	befehligtet	22	befehligte	23	befehligten	48	befehlig	49	befehligt	53	befehligt
beheimaten	0	beheimate	1	beheimaten	2	beheimatest	3	beheimatet	4	beheimatet	5	beheimaten	6	beheimatete	7	beheimateten	8	beheimatetest	9	beheimatetet	10	beheimatete	11	beheimateten	12	beheimate	13	beheimaten	14	beheimatest	15	beheimatet	16	beheimate	17	beheimaten	18	beheimatete	19	beheimateten	20	beheimatetest	21	beheimatetet	22	beheimatete	23	beheimateten	48	beheimat	49	beheimatet	53	beheimatet
beherbergen	0	beherberge	1	beherbergen	2	beherbergst	3	beherbergt	4	beherbergt	5	beherbergen	6	beherbergte	7	beherbergten	8	beherbergtest	9	beherbergtet	10	beherbergte	11	beherbergten	12	beherberge	13	beherbergen	14	beherbergest	15	beherberget	16	beherberge	17	beherbergen	18	beherbergte	19	beherbergten	20	beherbergtest	21	beherbergtet	22	beherbergte	23	beherbergten	26	beherbergst	28	beherbergt	30	beherbergte	31	beherbergten	32	beherbergtest	33	beherbergtet	34	beherbergte	35	beherbergten	42	beherbergte	43	beherbergten	44	beherbergtest	45	beherbergtet	46	beherbergte	47	beherbergten	48	beherberg	49	beherbergt	53	beherbergt
beherzigen	0	beherzige	1	beherzigen	2	beherzigst	3	beherzigt	4	beherzigt	5	beherzigen	6	beherzigte	7	beherzigten	8	beherzigtest	9	beherzigtet	10	beherzigte	11	beherzigten	12	beherzige	13	beherzigen	14	beherzigest	15	beherziget	16	beherzige	17	beherzigen	18	beherzigte	19	beherzigten	20	beherzigtest	21	beherzigtet	22	beherzigte	23	beherzigten	48	beherzig	49	beherzigt	53	beherzigt
beibehalten	51	beizubehalten
beigesellen	51	beizugesellen
bekanntgeben	53	bekanntgegeben
beklimmen	6	beklomm	7	beklommen	8	beklommst	9	beklommt	10	beklomm	11	beklommen	18	beklomme	19	beklommen	20	beklommest	21	beklommet	22	beklomme	23	beklommen	42	beklomme	43	beklommen	44	beklommest	45	beklommet	46	beklomme	47	beklommen
benachrichtigen	0	benachrichtige	1	benachrichtigen	2	benachrichtigst	3	benachrichtigt	4	benachrichtigt	5	benachrichtigen	6	benachrichtigte	7	benachrichtigten	8	benachrichtigtest	9	benachrichtigtet	10	benachrichtigte	11	benachrichtigten	12	benachrichtige	13	benachrichtigen	14	benachrichtigest	15	benachrichtiget	16	benachrichtige	17	benachrichtigen	18	benachrichtigte	19	benachrichtigten	20	benachrichtigtest	21	benachrichtigtet	22	benachrichtigte	23	benachrichtigten	48	benachrichtig	49	benachrichtigt	53	benachrichtigt
benachteiligen	0	benachteilige	1	benachteiligen	2	benachteiligst	3	benachteiligt	4	benachteiligt	5	benachteiligen	6	benachteiligte	7	benachteiligten	8	benachteiligtest	9	benachteiligtet	10	benachteiligte	11	benachteiligten	12	benachteilige	13	benachteiligen	14	benachteiligest	15	benachteiliget	16	benachteilige	17	benachteiligen	18	benachteiligte	19	benachteiligten	20	benachteiligtest	21	benachteiligtet	22	benachteiligte	23	benachteiligten	48	benachteilig	49	benachteiligt	53	benachteiligt
bereiterklären	51	bereitzuerklären
bergen	participle_past	borgen- like machen
bergsteigen	53	berggestiegen
bersten	participle_past	borsten- like machen	verb_pres_3_sg	birs- like machen
berücksichtigen	0	berücksichtige	1	berücksichtigen	2	berücksichtigst	3	berücksichtigt	4	berücksichtigt	5	berücksichtigen	6	berücksichtigte	7	berücksichtigten	8	berücksichtigtest	9	berücksichtigtet	10	berücksichtigte	11	berücksichtigten	12	berücksichtige	13	berücksichtigen	14	berücksichtigest	15	berücksichtiget	16	berücksichtige	17	berücksichtigen	18	berücksichtigte	19	berücksichtigten	20	berücksichtigtest	21	berücksichtigtet	22	berücksichtigte	23	berücksichtigten	48	berücksichtig	49	berücksichtigt	53	berücksichtigt
beschreiten	8	beschrittest	9	beschrittet	32	beschrittest	33	beschrittet
beschwingen	6	beschwingte	7	beschwingten	8	beschwingtest	9	beschwingtet	10	beschwingte	11	beschwingten	18	beschwingte	19	beschwingten	20	beschwingtest	21	beschwingtet	22	beschwingte	23	beschwingten	30	beschwingte	31	beschwingten	32	beschwingtest	33	beschwingtet	34	beschwingte	35	beschwingten	42	beschwingte	43	beschwingten	44	beschwingtest	45	beschwingtet	46	beschwingte	47	beschwingten	53	beschwingt
beschönigen	0	beschönige	1	beschönigen	2	beschönigst	3	beschönigt	4	beschönigt	5	beschönigen	6	beschönigte	7	beschönigten	8	beschönigtest	9	beschönigtet	10	beschönigte	11	beschönigten	12	beschönige	13	beschönigen	14	beschönigest	15	beschöniget	16	beschönige	17	beschönigen	18	beschönigte	19	beschönigten	20	beschönigtest	21	beschönigtet	22	beschönigte	23	beschönigten	48	beschönig	49	beschönigt	53	beschönigt
besserstellen	pl	besser- like wiederherstellen	verb_pres_1_pl	stellen besser- like wuzeln	verb_pret	besser- like wiederherstellen	verb_subj2	besser- like wiederherstellen	0	stelle besser	12	stelle besser	14	stellest besser	25	besserstellen	29	besserstellen	37	besserstellen	41	besserstellen	48	stell besser
beteiligen	0	beteilige	1	beteiligen	2	beteiligst	3	beteiligt	4	beteiligt	5	beteiligen	6	beteiligte	7	beteiligten	8	beteiligtest	9	beteiligtet	10	beteiligte	11	beteiligten	12	beteilige	13	beteiligen	14	beteiligest	15	beteiliget	16	beteilige	17	beteiligen	18	beteiligte	19	beteiligten	20	beteiligtest	21	beteiligtet	22	beteiligte	23	beteiligten	48	beteilig	49	beteiligt	53	beteiligt
bevollmächtigen	0	bevollmächtige	1	bevollmächtigen	2	bevollmächtigst	3	bevollmächtigt	4	bevollmächtigt	5	bevollmächtigen	6	bevollmächtigte	7	bevollmächtigten	8	bevollmächtigtest	9	bevollmächtigtet	10	bevollmächtigte	11	bevollmächtigten	12	bevollmächtige	13	bevollmächtigen	14	bevollmächtigest	15	bevollmächtiget	16	bevollmächtige	17	bevollmächtigen	18	bevollmächtigte	19	bevollmächtigten	20	bevollmächtigtest	21	bevollmächtigtet	22	bevollmächtigte	23	bevollmächtigten	48	bevollmächtig	49	bevollmächtigt	53	bevollmächtigt
bevormunden	0	bevormunde	1	bevormunden	2	bevormundest	3	bevormundet	4	bevormundet	5	bevormunden	6	bevormundete	7	bevormundeten	8	bevormundetest	9	bevormundetet	10	bevormundete	11	bevormundeten	12	bevormunde	13	bevormunden	14	bevormundest	15	bevormundet	16	bevormunde	17	bevormunden	18	bevormundete	19	bevormundeten	20	bevormundetest	21	bevormundetet	22	bevormundete	23	bevormundeten	48	bevormund	49	bevormundet	53	bevormundet
bevorstehen	4	steht bevor	5	stehen bevor	10	stand bevor	11	standen bevor	16	stehe bevor	17	stehen bevor	22	stände bevor	23	ständen bevor	51	bevorzustehen	53	bevorgestanden
bevorzugen	0	bevorzuge	1	bevorzugen	2	bevorzugst	3	bevorzugt	4	bevorzugt	5	bevorzugen	6	bevorzugte	7	bevorzugten	8	bevorzugtest	9	bevorzugtet	10	bevorzugte	11	bevorzugten	12	bevorzuge	13	bevorzugen	14	bevorzugest	15	bevorzuget	16	bevorzuge	17	bevorzugen	18	bevorzugte	19	bevorzugten	20	bevorzugtest	21	bevorzugtet	22	bevorzugte	23	bevorzugten	48	bevorzug	49	bevorzugt	53	bevorzugt
bewegen	2	bewegst	4	bewegt	24	bewege	25	bewegen	26	bewegst	27	bewegt	28	bewegt	29	bewegen	36	bewege	37	bewegen	38	bewegest	39	beweget	40	bewege	41	bewegen	48	beweg	50	bewegen	52	bewegend
beybehalten	51	beyzubehalten
beygeben	53	beygegeben
beyssen	participle_past	bissen- like machen	subj2	biss- like trinken	verb_pret	biss- like schmeißen	verb_pret_3_sg	biss- like schmeißen	verb_subj2	bisse- like machen
beyßen	participle_past	bissen- like machen	subj2	biss- like trinken	verb_pret	biss- like schmeißen	verb_pret_3_sg	biss- like schmeißen	verb_subj2	bisse- like machen
bezuschussen	0	bezuschusse	1	bezuschussen	2	bezuschusst	3	bezuschusst	4	bezuschusst	5	bezuschussen	6	bezuschusste	7	bezuschussten	8	bezuschusstest	9	bezuschusstet	10	bezuschusste	11	bezuschussten	12	bezuschusse	13	bezuschussen	14	bezuschussest	15	bezuschusset	16	bezuschusse	17	bezuschussen	18	bezuschusste	19	bezuschussten	20	bezuschusstest	21	bezuschusstet	22	bezuschusste	23	bezuschussten	48	bezuschuss	49	bezuschusst	53	bezuschusst
bitten	participle_past	beten- like machen	subj2	bät- like trinken	verb_pret	bat- like trinken	verb_pret_3_sg	bat- like heißen	verb_subj2	bäte- like machen
blankziehen	participle_past	blankgezogen- like kassieren	pl	zieht blank- like sein	verb_pres_1_pl	ziehen blank- like machen	0	ziehe blank	6	zog blank	12	ziehe blank	14	ziehest blank	15	ziehet blank	18	zöge blank	19	zögen blank	20	zögest blank	23	zögen blank	25	blankziehen	29	blankziehen	37	blankziehen	41	blankziehen	48	zieh blank	51	blankzuziehen
braten	2	brätst	26	brätst
brauchen	subj2	bräucht- like trinken	verb_subj2	bräuchte- like machen
breitschlagen	2	schlägtst breit	26	breitschlägtst
bringen	participle_past	bracht- like machen	subj2	brächt- like trinken	verb_pret	bracht- like trinken	verb_pret_3_sg	brachte- like machen	verb_subj2	brächte- like machen
danksagen	51	zu danksagen
darlegen	2	legst dar	4	legt dar	6	legte dar	7	legten dar	8	legtest dar	9	legtet dar	10	legte dar	11	legten dar	18	legte dar	19	legten dar	20	legtest dar	21	legtet dar	22	legte dar	23	legten dar	48	leg dar
davonreisen	51	davonzureisen	53	davongereist
dazugehören	51	dazuzugehören
deklarieren	0	deklariere	1	deklarieren	2	deklarierst	3	deklariert	4	deklariert	5	deklarieren	6	deklarierte	7	deklarierten	8	deklariertest	9	deklariertet	10	deklarierte	11	deklarierten	12	deklariere	13	deklarieren	14	deklarierest	15	deklarieret	16	deklariere	17	deklarieren	18	deklarierte	19	deklarierten	20	deklariertest	21	deklariertet	22	deklarierte	23	deklarierten	48	deklarier	49	deklariert
denken	participle_past	dacht- like machen	subj2	dächt- like trinken	verb_pret	dacht- like trinken	verb_pret_3_sg	dachte- like machen	verb_subj2	dächte- like machen
denkmalschützen	53	denkmalgeschützt
dingen	verb_pret	dingt- like trinken	verb_pret_3_sg	dingte- like machen	19	dängen	23	dängen
downloaden	51	zu downloaden
dreinreden	0	rede drein	1	reden drein	3	redet drein	12	rede drein	13	reden drein	14	redest drein	17	reden drein	20	redetest drein	25	dreinreden	29	dreinreden	37	dreinreden	41	dreinreden	48	red drein	51	dreinzureden	53	dreingeredet
dreschen	24	dresche	27	drescht	36	dresche	38	dreschest	39	dreschet	40	dresche	48	drisch	50	dreschen
durchkomponieren	51	durchzukomponieren
durchschreiten	8	durchschrittest	9	durchschrittet	32	durchschrittest	33	durchschrittet
dünken	participle_past	deucht- like machen	verb_pret	deucht- like trinken	verb_pret_3_sg	deuchte- like machen	19	dünkten	23	dünkten
e-mailen	53	geemailt
ehebrechen	53	ehegebrochen
einbegreifen	51	einzubegreifen
einbehalten	51	einzubehalten
einbekennen	51	einzubekennen
einberufen	51	einzuberufen
einbestellen	51	einzubestellen
einbetonieren	51	einzubetonieren
einbeziehen	51	einzubeziehen
eindeutschen	51	einzudeutschen	53	eingedeutscht
einflechten	2	flichtst ein	4	flicht ein	6	flocht ein	7	flochten ein	8	flochtest ein	9	flochtet ein	10	flocht ein	11	flochten ein	18	flöchte ein	19	flöchten ein	20	flöchtest ein	21	flöchtet ein	22	flöchte ein	23	flöchten ein	26	einflichtst	28	einflicht	30	einflocht	31	einflochten	32	einflochtest	33	einflochtet	34	einflocht	35	einflochten	42	einflöchte	43	einflöchten	44	einflöchtest	45	einflöchtet	46	einflöchte	47	einflöchten	48	flicht ein	53	eingeflochten
eingestehen	51	einzugestehen
einherschreiten	8	schrittest einher	9	schrittet einher	32	einherschrittest	33	einherschrittet
einleuchten	51	einzuleuchten	53	eingeleuchtet
einpreisen	6	preiste ein	7	preisten ein	8	preistest ein	9	preistet ein	10	preiste ein	11	preisten ein	18	preiste ein	19	preisten ein	20	preistest ein	21	preistet ein	22	preiste ein	23	preisten ein	30	einpreiste	31	einpreisten	32	einpreistest	33	einpreistet	34	einpreiste	35	einpreisten	42	einpreiste	43	einpreisten	44	einpreistest	45	einpreistet	46	einpreiste	47	einpreisten	53	eingepreist
einreisen	51	einzureisen	53	eingereist
einrexen	51	einzurexen	53	eingerext
einsaugen	6	sog ein	7	sogen ein	8	sogst ein	9	sogt ein	10	sog ein	11	sogen ein	19	sögen ein	23	sögen ein	30	einsog	31	einsogen	32	einsogst	33	einsogt	34	einsog	35	einsogen	53	eingesogen
einschmelzen	53	einschmolzen
einschreiten	7	schritten ein	8	schrittest ein	9	schrittet ein	11	schritten ein	19	schritten ein	23	schritten ein	32	einschrittest	33	einschrittet
einvernehmen	51	einzuvernehmen
einwenden	6	wandte ein	7	wandten ein	8	wandtest ein	9	wandtet ein	10	wandte ein	11	wandten ein	18	wandte ein	19	wandten ein	20	wandtest ein	21	wandtet ein	22	wandte ein	23	wandten ein	30	einwandte	31	einwandten	32	einwandtest	33	einwandtet	34	einwandte	35	einwandten	42	einwandte	43	einwandten	44	einwandtest	45	einwandtet	46	einwandte	47	einwandten	53	eingewandt
eislaufen	participle_past	eisgelaufen- like kassieren	pl	lauft eis- like sein	subj2	eislief- like trinken	verb_pres_1_pl	laufen eis- like machen	verb_pret_3_sg	eislief- like heißen	0	laufe eis	2	läufst eis	4	läuft eis	6	lief eis	10	lief eis	12	laufe eis	14	laufest eis	15	laufet eis	18	liefe eis	20	liefest eis	22	liefe eis	25	eislaufen	29	eislaufen	37	eislaufen	41	eislaufen	48	lauf eis	51	eiszulaufen
empfahen	participle_past	empfangen- like kassieren	subj2	empfing- like trinken	verb_pret	empfing- like trinken	verb_pret_3_sg	empfing- like heißen	verb_subj2	empfinge- like machen
empfangen	participle_past	empfangen- like kassieren	subj2	empfing- like trinken	verb_pret	empfing- like trinken	verb_pret_3_sg	empfing- like heißen	verb_subj2	empfinge- like machen
empfehlen	53	empfohlen
empfinden	53	empfunden
endlagern	53	endgelagert
entflechten	2	entflichtst	26	entflichtst
entsenden	participle_past	entsandt- like kassieren	subj2	entsandt- like trinken	verb_pret	entsandt- like trinken	verb_pret_3_sg	entsandte- like machen	verb_subj2	entsandte- like machen
erklimmen	6	erklomm	7	erklommen	8	erklommst	9	erklommt	10	erklomm	11	erklommen	18	erklömme	19	erklömmen	20	erklömmest	21	erklömmet	22	erklömme	23	erklömmen	42	erklömme	43	erklömmen	44	erklömmest	45	erklömmet	46	erklömme	47	erklömmen
erkundigen	0	erkundige	1	erkundigen	2	erkundigst	3	erkundigt	4	erkundigt	5	erkundigen	6	erkundigte	7	erkundigten	8	erkundigtest	9	erkundigtet	10	erkundigte	11	erkundigten	12	erkundige	13	erkundigen	14	erkundigest	15	erkundiget	16	erkundige	17	erkundigen	18	erkundigte	19	erkundigten	20	erkundigtest	21	erkundigtet	22	erkundigte	23	erkundigten	48	erkundig	49	erkundigt	53	erkundigt
erleichtern	0	erleichtre	1	erleichtern	2	erleichterst	3	erleichtert	4	erleichtert	5	erleichtern	6	erleichterte	7	erleichterten	8	erleichtertest	9	erleichtertet	10	erleichterte	11	erleichterten	12	erleichtere	13	erleichtern	14	erleichterest	15	erleichteret	16	erleichtere	17	erleichtern	18	erleichterte	19	erleichterten	20	erleichtertest	21	erleichtertet	22	erleichterte	23	erleichterten	24	erleichtre	37	erleichtern	41	erleichtern	48	erleichtre	49	erleichtert	53	erleichtert
erleschen	24	erlesche	25	erleschen	27	erlescht	29	erleschen	36	erlesche	37	erleschen	38	erleschest	39	erleschet	40	erlesche	41	erleschen	48	erlisch	50	erleschen	52	erleschend
ermitteln	0	ermittle	1	ermitteln	2	ermittelst	3	ermittelt	4	ermittelt	5	ermitteln	6	ermittelte	7	ermittelten	8	ermitteltest	9	ermitteltet	10	ermittelte	11	ermittelten	12	ermittele	13	ermitteln	14	ermittelest	15	ermittelet	16	ermittele	17	ermitteln	18	ermittelte	19	ermittelten	20	ermitteltest	21	ermitteltet	22	ermittelte	23	ermittelten	48	ermittle	49	ermittelt	53	ermittelt
erobern	0	erobre	13	erobern	17	erobern	24	erobre	37	erobern	41	erobern	48	erobre
erschrecken	participle_past	erschrocken- like kassieren	subj2	erschräk- like trinken	verb_pret	erschrak- like trinken	verb_pret_3_sg	erschrak- like heißen	verb_subj2	erschräke- like machen
ersinnen	53	ersonnen
erstaufführen	51	erstaufzuführen	53	erstaufgeführt
essen	participle_past	gessen- like machen	subj2	äß- like trinken	verb_pres_3_sg	iss- like machen	verb_pret	aß- like schmeißen	verb_pret_3_sg	aß- like schmeißen	verb_subj2	äße- like machen	48	iss
fallen	subj2	fiel- like trinken	verb_pret	fiel- like trinken	verb_pret_3_sg	fiel- like heißen	verb_subj2	fiele- like machen
fangen	subj2	fing- like trinken	verb_pret	fing- like trinken	verb_pret_3_sg	fing- like heißen	verb_subj2	finge- like machen
fechten	participle_past	fochten- like machen	sg	fecht- like machen
fehlbesetzen	51	fehlzubesetzen
fehlinterpretieren	51	fehlzuinterpretieren
feinabstimmen	participle_past	feinabgestimmt- like kassieren	pl	stimmt fein ab- like sein	verb_pres_1_pl	stimmen fein ab- like machen	0	stimme fein ab	7	stimmten fein ab	9	stimmtet fein ab	12	stimme fein ab	14	stimmest fein ab	15	stimmet fein ab	18	stimmte fein ab	20	stimmtest fein ab	25	feinabstimmen	29	feinabstimmen	37	feinabstimmen	41	feinabstimmen	48	stimm fein ab	51	feinabzustimmen
festsaugen	6	sog fest	7	sogen fest	8	sogst fest	9	sogt fest	10	sog fest	11	sogen fest	19	sögen fest	23	sögen fest	30	festsog	31	festsogen	32	festsogst	33	festsogt	34	festsog	35	festsogen	53	festgesogen
flachlegen	participle_past	flachgelegt- like kassieren	pl	legt flach- like sein	verb_pres_1_pl	legen flach- like machen	0	lege flach	12	lege flach	14	legest flach	15	leget flach	20	legtest flach	25	flachlegen	29	flachlegen	37	flachlegen	41	flachlegen	48	leg flach	51	flachzulegen
fortbestehen	51	fortzubestehen
fortbewegen	1	bewegen fort	2	bewegst fort	4	bewegt fort	5	bewegen fort	6	bewegte fort	7	bewegten fort	8	bewegtest fort	9	bewegtet fort	10	bewegte fort	11	bewegten fort	12	bewege fort	14	bewegest fort	15	beweget fort	16	bewege fort	18	bewegte fort	19	bewegten fort	20	bewegtest fort	21	bewegtet fort	22	bewegte fort	23	bewegten fort	24	fortbewege	25	fortbewegen	26	fortbewegst	27	fortbewegt	28	fortbewegt	29	fortbewegen	30	fortbewegte	31	fortbewegten	32	fortbewegtest	33	fortbewegtet	34	fortbewegte	35	fortbewegten	36	fortbewege	37	fortbewegen	38	fortbewegest	39	fortbeweget	40	fortbewege	41	fortbewegen	42	fortbewegte	43	fortbewegten	44	fortbewegtest	45	fortbewegtet	46	fortbewegte	47	fortbewegten	48	beweg fort	50	fortbewegen	51	fortzubewegen	52	fortbewegend	53	fortbewegt
fortreisen	51	fortzureisen	53	fortgereist
fortschaffen	6	schaffte fort	7	schafften fort	8	schafftest fort	9	schafftet fort	10	schaffte fort	11	schafften fort	18	schaffte fort	19	schafften fort	20	schafftest fort	21	schafftet fort	22	schaffte fort	23	schafften fort	30	fortschaffte	31	fortschafften	32	fortschafftest	33	fortschafftet	34	fortschaffte	35	fortschafften	42	fortschaffte	43	fortschafften	44	fortschafftest	45	fortschafftet	46	fortschaffte	47	fortschafften	53	fortgeschafft
fortschleifen	6	schleifte fort	7	schleiften fort	8	schleiftest fort	9	schleiftet fort	10	schleifte fort	11	schleiften fort	18	schleifte fort	19	schleiften fort	20	schleiftest fort	21	schleiftet fort	22	schleifte fort	23	schleiften fort	30	fortschleifte	31	fortschleiften	32	fortschleiftest	33	fortschleiftet	34	fortschleifte	35	fortschleiften	42	fortschleifte	43	fortschleiften	44	fortschleiftest	45	fortschleiftet	46	fortschleifte	47	fortschleiften	53	fortgeschleift
freikommen	6	kam frei	7	kamen frei	8	kamst frei	9	kamt frei	10	kam frei	11	kamen frei	18	kame frei	19	kamen frei	20	kamest frei	21	kamet frei	22	kame frei	23	kamen frei	42	freikame	43	freikamen	44	freikamest	45	freikamet	46	freikame	47	freikamen
fremdeln	24	fremdle	37	fremdeln	41	fremdeln	48	fremdle
gebären	2	gebierst	4	gebiert	6	gebar	7	gebaren	8	gebarst	9	gebart	10	gebar	11	gebaren	18	gebäre	19	gebären	20	gebärest	21	gebäret	22	gebäre	23	gebären	26	gebierst	28	gebiert	30	gebar	31	gebaren	32	gebarst	33	gebart	34	gebar	35	gebaren	42	gebäre	43	gebären	44	gebärest	45	gebäret	46	gebäre	47	gebären	48	gebier	53	geboren
gedeihen	6	gedieh	7	gediehen	8	gediehst	9	gedieht	10	gedieh	11	gediehen	18	gediehe	19	gediehen	20	gediehest	21	gediehet	22	gediehe	23	gediehen	30	gedieh	31	gediehen	32	gediehst	33	gedieht	34	gedieh	35	gediehen	42	gediehe	43	gediehen	44	gediehest	45	gediehet	46	gediehe	47	gediehen	53	gediehen
gehen	participle_past	gangen- like machen	subj2	ging- like trinken	verb_pret	ging- like trinken	verb_pret_3_sg	ging- like heißen	verb_subj2	ginge- like machen
gelieren	6	gelierte	7	gelierten	8	geliertest	9	geliertet	10	gelierte	11	gelierten	18	gelierte	19	gelierten	20	geliertest	21	geliertet	22	gelierte	23	gelierten	30	gelierte	31	gelierten	32	geliertest	33	geliertet	34	gelierte	35	gelierten	42	gelierte	43	gelierten	44	geliertest	45	geliertet	46	gelierte	47	gelierten	53	geliert
gelten	participle_past	golten- like machen	verb_pres_3_sg	gil- like machen	2	giltst	26	giltst
genesen	2	genest	4	genest	8	genasest	26	genest	28	genest	32	genasest	48	genes
gerinnen	53	geronnen
gernhaben	participle_past	rngehabt- like machen	pl	habt gern- like sein	subj2	gernhätt- like trinken	verb_pres_1_pl	haben gern- like machen	verb_pres_3_sg	gernha- like machen	verb_pret	hatten ger- like machen	verb_pret_3_sg	gernhatte- like machen	verb_subj2	hätten ger- like machen	0	habe gern	2	hast gern	4	hat gern	6	hatte gern	8	hattest gern	9	hattet gern	10	hatte gern	12	habe gern	14	habest gern	15	habet gern	18	hätte gern	20	hättest gern	21	hättet gern	22	hätte gern	25	gernhaben	29	gernhaben	37	gernhaben	41	gernhaben	48	hab gern	51	gernzuhaben
gleiten	verb_pret	glitt- like trinken	verb_pret_3_sg	glitt- like heißen
glimmen	subj2	glömm- like trinken	verb_pret	glomm- like trinken	verb_pret_3_sg	glomm- like heißen	verb_subj2	glömme- like machen
googlen	participle_past	googlt- like machen
grossschreiben	participle_past	grossgeschrieben- like kassieren	pl	schreibt gross- like sein	verb_pres_1_pl	schreiben gross- like machen	0	schreibe gross	12	schreibe gross	14	schreibest gross	15	schreibet gross	18	schriebe gross	20	schriebest gross	25	grossschreiben	29	grossschreiben	37	grossschreiben	41	grossschreiben	48	schreib gross	51	grosszuschreiben
gären	participle_past	goren- like machen	subj2	gör- like trinken	verb_pret	gor- like trinken	verb_pret_3_sg	gor- like heißen	verb_subj2	göre- like machen
haben	subj2	hätt- like trinken	verb_pres_3_sg	ha- like machen	verb_pret	hatt- like trinken	verb_pret_3_sg	hatte- like machen	verb_subj2	hätte- like machen
halten	2	hältst	26	hältst
hauen	participle_past	hauen- like machen
heben	sg	heb- like machen	verb_pres_3_sg	heb- like machen
heiligsprechen	participle_past	heiliggesprochen- like kassieren	pl	sprecht heilig- like sein	verb_pres_1_pl	sprechen heilig- like machen	0	spreche heilig	2	sprichst heilig	4	spricht heilig	6	sprach heilig	12	spreche heilig	14	sprechest heilig	15	sprechet heilig	18	spräche heilig	19	sprächen heilig	20	sprächest heilig	23	sprächen heilig	25	heiligsprechen	29	heiligsprechen	37	heiligsprechen	41	heiligsprechen	48	sprich heilig	51	heiligzusprechen
heimreisen	51	heimzureisen	53	heimgereist
heirathen	48	heirath
heissen	subj2	hiess- like trinken	verb_pret	hiess- like schmeißen	verb_pret_3_sg	hiess- like schmeißen	verb_subj2	hiesse- like machen
heißen	participle_past	heißen- like machen	verb_pret	hieß- like schmeißen	verb_pret_3_sg	hieß- like schmeißen
hellsehen	participle_past	hellgesehen- like kassieren	pl	seht hell- like sein	verb_pres_1_pl	sehen hell- like machen	0	sehe hell	2	siehst hell	4	sieht hell	6	sah hell	12	sehe hell	14	sehest hell	15	sehet hell	18	sähe hell	19	sähen hell	20	sähest hell	23	sähen hell	25	hellsehen	29	hellsehen	37	hellsehen	41	hellsehen	48	sieh hell	51	hellzusehen
herabwerfen	0	wirft herab	2	wirftst herab	24	herabwirft	26	herabwirftst
heraufbeschwören	51	heraufzubeschwören
herausbekommen	51	herauszubekommen
herausschaffen	6	schaffte heraus	7	schafften heraus	8	schafftest heraus	9	schafftet heraus	10	schaffte heraus	11	schafften heraus	18	schaffte heraus	19	schafften heraus	20	schafftest heraus	21	schafftet heraus	22	schaffte heraus	23	schafften heraus	30	herausschaffte	31	herausschafften	32	herausschafftest	33	herausschafftet	34	herausschaffte	35	herausschafften	42	herausschaffte	43	herausschafften	44	herausschafftest	45	herausschafftet	46	herausschaffte	47	herausschafften	53	herausgeschafft
herbeischaffen	6	schaffte herbei	7	schafften herbei	8	schafftest herbei	9	schafftet herbei	10	schaffte herbei	11	schafften herbei	18	schaffte herbei	19	schafften herbei	20	schafftest herbei	21	schafftet herbei	22	schaffte herbei	23	schafften herbei	30	herbeischaffte	31	herbeischafften	32	herbeischafftest	33	herbeischafftet	34	herbeischaffte	35	herbeischafften	42	herbeischaffte	43	herbeischafften	44	herbeischafftest	45	herbeischafftet	46	herbeischaffte	47	herbeischafften	53	herbeigeschafft
herreisen	51	herzureisen	53	hergereist
herumalbern	51	herumzualbern	53	herumgealbert
herumbewegen	1	bewegen herum	2	bewegst herum	4	bewegt herum	5	bewegen herum	6	bewegte herum	7	bewegten herum	8	bewegtest herum	9	bewegtet herum	10	bewegte herum	11	bewegten herum	12	bewege herum	14	bewegest herum	15	beweget herum	16	bewege herum	18	bewegte herum	19	bewegten herum	20	bewegtest herum	21	bewegtet herum	22	bewegte herum	23	bewegten herum	24	herumbewege	25	herumbewegen	26	herumbewegst	27	herumbewegt	28	herumbewegt	29	herumbewegen	30	herumbewegte	31	herumbewegten	32	herumbewegtest	33	herumbewegtet	34	herumbewegte	35	herumbewegten	36	herumbewege	37	herumbewegen	38	herumbewegest	39	herumbeweget	40	herumbewege	41	herumbewegen	42	herumbewegte	43	herumbewegten	44	herumbewegtest	45	herumbewegtet	46	herumbewegte	47	herumbewegten	48	beweg herum	50	herumbewegen	51	herumzubewegen	52	herumbewegend	53	herumbewegt
herumgeistern	51	herumzugeistern	53	herumgegeistert
herumkommandieren	51	herumzukommandieren
herumreisen	51	herumzureisen	53	herumgereist
heyßen	subj2	hieß- like trinken	verb_pret	hieß- like schmeißen	verb_pret_3_sg	hieß- like schmeißen	verb_subj2	hieße- like machen
hierhergehören	51	hierherzugehören
hinbekommen	51	hinzubekommen
hineinbewegen	1	bewegen hinein	2	bewegst hinein	4	bewegt hinein	5	bewegen hinein	6	bewegte hinein	7	bewegten hinein	8	bewegtest hinein	9	bewegtet hinein	10	bewegte hinein	11	bewegten hinein	12	bewege hinein	14	bewegest hinein	15	beweget hinein	16	bewege hinein	18	bewegte hinein	19	bewegten hinein	20	bewegtest hinein	21	bewegtet hinein	22	bewegte hinein	23	bewegten hinein	24	hineinbewege	25	hineinbewegen	26	hineinbewegst	27	hineinbewegt	28	hineinbewegt	29	hineinbewegen	30	hineinbewegte	31	hineinbewegten	32	hineinbewegtest	33	hineinbewegtet	34	hineinbewegte	35	hineinbewegten	36	hineinbewege	37	hineinbewegen	38	hineinbewegest	39	hineinbeweget	40	hineinbewege	41	hineinbewegen	42	hineinbewegte	43	hineinbewegten	44	hineinbewegtest	45	hineinbewegtet	46	hineinbewegte	47	hineinbewegten	48	beweg hinein	50	hineinbewegen	51	hineinzubewegen	52	hineinbewegend	53	hineinbewegt
hineininterpretieren	51	hineinzuinterpretieren
hineinversetzen	51	hineinzuversetzen
hingehören	51	hinzugehören
hinreisen	51	hinzureisen	53	hingereist
hinterherreisen	51	hinterherzureisen	53	hinterhergereist
hinzubekommen	51	hinzuzubekommen
hinüberkönnen	participle_past	hinübergekonnt- like kassieren	verb_pres_1_pl	können hinüber- like machen	verb_pres_3_sg	hinüberkann- like halten	verb_pret_3_sg	hinüberkonnte- like machen	0	kann hinüber	2	kannst hinüber	3	könnt hinüber	4	kann hinüber	6	konnte hinüber	10	konnte hinüber	12	könne hinüber	14	könnest hinüber	19	könnten hinüber	20	könntest hinüber	23	könnten hinüber	24	hinüberkann	25	hinüberkönnen	29	hinüberkönnen	37	hinüberkönnen	41	hinüberkönnen	51	hinüberzukönnen
hängen	participle_past	hangen- like machen	subj2	hing- like trinken	verb_pret	hing- like trinken	verb_pret_3_sg	hing- like heißen	verb_subj2	hinge- like machen
hängenlassen	53	hängengelassen
höherstufen	participle_past	höhergestuft- like kassieren	pl	stuft höher- like sein	verb_pres_1_pl	stufen höher- like machen	0	stufe höher	12	stufe höher	14	stufest höher	15	stufet höher	20	stuftest höher	25	höherstufen	29	höherstufen	37	höherstufen	41	höherstufen	48	stuf höher	51	höherzustufen
kahlscheren	participle_past	kahlgeschoren- like kassieren	pl	schert kahl- like sein	verb_pres_1_pl	scheren kahl- like machen	verb_pres_3_sg	kahlschier- like machen	0	schere kahl	2	schierst kahl	4	schiert kahl	6	schor kahl	12	schere kahl	14	scherest kahl	15	scheret kahl	18	schöre kahl	19	schören kahl	20	schörest kahl	23	schören kahl	25	kahlscheren	29	kahlscheren	37	kahlscheren	41	kahlscheren	48	schier kahl	51	kahlzuscheren
kaputtreparieren	51	kaputtzureparieren
kennenlernen	0	lerne kennen	1	lernen kennen	3	lernt kennen	7	lernten kennen	12	lerne kennen	13	lernen kennen	14	lernest kennen	17	lernen kennen	20	lerntest kennen	25	kennenlernen	29	kennenlernen	37	kennenlernen	41	kennenlernen	48	lern kennen	51	kennenzulernen	53	kennengelernt
klugreden	participle_past	kluggeredet- like kassieren	pl	redet klug- like sein	verb_pres_1_pl	reden klug- like machen	0	rede klug	12	rede klug	14	redest klug	20	redetest klug	25	klugreden	29	klugreden	37	klugreden	41	klugreden	48	red klug	51	klugzureden
kommen	participle_past	kommen- like machen	subj2	käm- like trinken	verb_pret	kam- like trinken	verb_pret_3_sg	kam- like heißen	verb_subj2	käme- like machen
krauchen	participle_past	krochen- like machen	subj2	kröch- like trinken	verb_pret	kroch- like trinken	verb_pret_3_sg	kroch- like heißen	verb_subj2	kröche- like machen
kundgeben	53	kundgegeben
können	participle_past	konnt- like machen	sg	kann- like sein	verb_pres_3_sg	kann- like halten	verb_pret	konnt- like trinken	verb_pret_3_sg	konnte- like machen	19	könnten	23	könnten
kürzertreten	participle_past	kürzergetreten- like kassieren	pl	tretet kürzer- like sein	verb_pres_1_pl	treten kürzer- like machen	0	trete kürzer	2	trittst kürzer	4	tritt kürzer	6	trat kürzer	9	tratet kürzer	12	trete kürzer	14	tretest kürzer	18	träte kürzer	19	träten kürzer	20	trätest kürzer	23	träten kürzer	25	kürzertreten	26	kürzertrittst	28	kürzertritt	29	kürzertreten	37	kürzertreten	41	kürzertreten	48	tritt kürzer	51	kürzerzutreten
laden	2	lädst	4	lädt	26	lädst	28	lädt
lahmlegen	participle_past	lahmgelegt- like kassieren	pl	legt lahm- like sein	verb_pres_1_pl	legen lahm- like machen	0	lege lahm	12	lege lahm	14	legest lahm	15	leget lahm	20	legtest lahm	25	lahmlegen	29	lahmlegen	37	lahmlegen	41	lahmlegen	48	leg lahm	51	lahmzulegen
lassen	subj2	ließ- like trinken	verb_pret	ließ- like schmeißen	verb_pret_3_sg	ließ- like schmeißen	verb_subj2	ließe- like machen
laufen	subj2	lief- like trinken	verb_pret	lief- like trinken	verb_pret_3_sg	lief- like heißen	verb_subj2	liefe- like machen
leerrauchen	53	leergeraucht
leiden	participle_past	litten- like machen	subj2	litt- like trinken	verb_pret	litt- like trinken	verb_pret_3_sg	litt- like heißen	verb_subj2	litte- like machen
leidtun	lemma	leidtu- like gaberln	subj2	leidtät- like trinken	verb_pret_3_sg	leidtat- like heißen	1	tun leid	5	tun leid	6	tat leid	7	taten leid	8	tatest leid	9	tatet leid	10	tat leid	11	taten leid	12	tue leid	14	tuest leid	16	tue leid	18	täte leid	19	täten leid	22	täte leid	23	täten leid	24	leidtue	26	leidtust	28	leidtut	52	leidtuend
lesen	8	lasest	32	lasest
liebgewinnen	participle_past	liebgewonnen- like kassieren	pl	gewinnt lieb- like sein	verb_pres_1_pl	gewinnen lieb- like machen	0	gewinne lieb	6	gewann lieb	12	gewinne lieb	14	gewinnest lieb	15	gewinnet lieb	18	gewänne lieb	19	gewännen lieb	20	gewännest lieb	23	gewännen lieb	25	liebgewinnen	29	liebgewinnen	37	liebgewinnen	41	liebgewinnen	48	gewinn lieb	51	liebzugewinnen
liegen	participle_past	legen- like machen	subj2	läg- like trinken	verb_pret	lag- like trinken	verb_pret_3_sg	lag- like heißen	verb_subj2	läge- like machen
lobsagen	53	lobgesagt
lobsingen	53	lobgesungen
lügen	participle_past	logen- like machen	subj2	lög- like trinken	verb_pret	log- like trinken	verb_pret_3_sg	log- like heißen	verb_subj2	löge- like machen
machinieren	pl	rt ma chi nie- like sein	verb_pres_1_pl	ren ma chi nie- like machen	0	re ma chi nie	9	rtet ma chi nie	12	re ma chi nie	14	rest ma chi nie	15	ret ma chi nie	18	rte ma chi nie	20	rtest ma chi nie	25	machinieren	29	machinieren	37	machinieren	41	machinieren	48	r ma chi nie	51	machiniezuren
maschineschreiben	participle_past	maschinegeschrieben- like kassieren	pl	schreibt maschine- like sein	verb_pres_1_pl	schreiben maschine- like machen	0	schreibe maschine	12	schreibe maschine	14	schreibest maschine	15	schreibet maschine	18	schriebe maschine	20	schriebest maschine	25	maschineschreiben	29	maschineschreiben	37	maschineschreiben	41	maschineschreiben	48	schreib maschine	51	maschinezuschreiben
mattsetzen	participle_past	mattgesetzt- like kassieren	pl	setzt matt- like sein	verb_pres_1_pl	setzen matt- like machen	0	setze matt	7	setzten matt	8	setztest matt	12	setze matt	14	setzest matt	15	setzet matt	20	setztest matt	25	mattsetzen	29	mattsetzen	37	mattsetzen	41	mattsetzen	48	setz matt	51	mattzusetzen
mausrutschen	51	mauszurutschen	53	mausgerutscht
meßen	8	maßest	32	maßest	53	gemeßen
mitabstimmen	participle_past	mitabgestimmt- like kassieren	pl	stimmt mit ab- like sein	verb_pres_1_pl	stimmen mit ab- like machen	0	stimme mit ab	2	stimmst mit ab	7	stimmten mit ab	8	stimmtest mit ab	9	stimmtet mit ab	12	stimme mit ab	14	stimmest mit ab	15	stimmet mit ab	18	stimmte mit ab	20	stimmtest mit ab	25	mitabstimmen	29	mitabstimmen	37	mitabstimmen	41	mitabstimmen	48	stimm mit ab	51	mitabzustimmen
mitbekommen	51	mitzubekommen
mitbestimmen	51	mitzubestimmen
miterleben	51	mitzuerleben
mitreisen	51	mitzureisen	53	mitgereist
mittagessen	53	mittaggegessen
mitunterzeichnen	51	mitzuunterzeichnen
muessen	participle_past	musst- like machen	sg	musst- like sein	verb_pres_3_sg	muss- like machen	verb_pret	musst- like trinken	verb_pret_3_sg	musste- like machen	19	muessten	23	muessten
mögen	participle_past	mocht- like machen	sg	mag- like sein	subj2	möcht- like trinken	verb_pres_3_sg	mag- like halten	verb_pret	mocht- like trinken	verb_pret_3_sg	mochte- like machen	verb_subj2	möchte- like machen
müssen	sg	muss- like sein	verb_pres_3_sg	muss- like halten
nachbehandeln	51	nachzubehandeln
nachbestellen	51	nachzubestellen
nachgeraten	51	nachzugeraten
nachreisen	51	nachzureisen	53	nachgereist
nachsalzen	53	nachgesalzt
nachtwandeln	0	nachtwandle	13	nachtwandeln	17	nachtwandeln	24	nachtwandle	37	nachtwandeln	41	nachtwandeln	48	nachtwandle	53	nachtgewandelt
nachverhandeln	51	nachzuverhandeln
nachvollziehen	51	nachzuvollziehen
nehmen	participle_past	nommen- like machen	verb_pres_3_sg	nimm- like machen	48	nimm
neustarten	participle_past	neugestartet- like kassieren	pl	startet neu- like sein	verb_pres_1_pl	starten neu- like machen	0	starte neu	12	starte neu	14	startest neu	20	startetest neu	25	neustarten	29	neustarten	37	neustarten	41	neustarten	48	start neu	51	neuzustarten
niederhauen	53	niedergehaut
nieseln	16	niesele	40	niesele
notlanden	53	notgelandet
nottun	lemma	nottu- like gaberln	subj2	nottät- like trinken	verb_pret_3_sg	nottat- like heißen	1	tun not	5	tun not	6	tat not	7	taten not	8	tatest not	9	tatet not	10	tat not	11	taten not	12	tue not	14	tuest not	16	tue not	18	täte not	19	täten not	22	täte not	23	täten not	24	nottue	26	nottust	28	nottut	52	nottuend
notzwingen	53	notzwungen
obwalten	51	zu obwalten
preisen	verb_pret	pries- like schmeißen	verb_pret_3_sg	pries- like schmeißen
preisgeben	participle_past	preisgegeben- like kassieren	pl	gebt preis- like sein	verb_pres_1_pl	geben preis- like machen	0	gebe preis	2	gibst preis	4	gibt preis	6	gab preis	12	gebe preis	14	gebest preis	15	gebet preis	18	gäbe preis	19	gäben preis	20	gäbest preis	23	gäben preis	25	preisgeben	29	preisgeben	37	preisgeben	41	preisgeben	48	gib preis	51	preiszugeben
ranlassen	53	rangelassen
rantragen	0	trage ran	1	tragen ran	2	trägst ran	3	tragt ran	4	trägt ran	5	tragen ran	6	trug ran	7	trugen ran	8	trugst ran	9	trugt ran	10	trug ran	11	trugen ran	12	trage ran	13	tragen ran	14	tragest ran	15	traget ran	16	trage ran	17	tragen ran	18	trüge ran	19	trügen ran	22	trüge ran	23	trügen ran	25	rantragen	29	rantragen	37	rantragen	41	rantragen	48	trag ran	49	tragt ran
raten	2	rätst	26	rätst
rausbekommen	51	rauszubekommen
rauslassen	2	lasst raus	4	lasst raus	6	lasste raus	7	lassten raus	8	lasstest raus	9	lasstet raus	10	lasste raus	11	lassten raus	18	lasste raus	19	lassten raus	20	lasstest raus	21	lasstet raus	22	lasste raus	23	lassten raus	26	rauslasst	28	rauslasst	30	rauslasste	31	rauslassten	32	rauslasstest	33	rauslasstet	34	rauslasste	35	rauslassten	42	rauslasste	43	rauslassten	44	rauslasstest	45	rauslasstet	46	rauslasste	47	rauslassten	53	rausgelasst
rauswaschen	2	waschst raus	4	wascht raus	6	waschte raus	7	waschten raus	8	waschtest raus	9	waschtet raus	10	waschte raus	11	waschten raus	18	waschte raus	19	waschten raus	20	waschtest raus	21	waschtet raus	22	waschte raus	23	waschten raus	26	rauswaschst	28	rauswascht	30	rauswaschte	31	rauswaschten	32	rauswaschtest	33	rauswaschtet	34	rauswaschte	35	rauswaschten	42	rauswaschte	43	rauswaschten	44	rauswaschtest	45	rauswaschtet	46	rauswaschte	47	rauswaschten	53	rausgewascht
rechtdrehen	0	drehe recht	1	drehen recht	3	dreht recht	12	drehe recht	13	drehen recht	14	drehest recht	17	drehen recht	20	drehtest recht	25	rechtdrehen	29	rechtdrehen	37	rechtdrehen	41	rechtdrehen	48	dreh recht	51	rechtzudrehen	53	rechtgedreht
rechtschreiben	6	rechtschrieb	7	rechtschrieben	8	rechtschriebst	9	rechtschriebt	10	rechtschrieb	11	rechtschrieben	18	rechtschriebe	19	rechtschrieben	20	rechtschriebest	21	rechtschriebet	22	rechtschriebe	23	rechtschrieben	30	rechtschrieb	31	rechtschrieben	32	rechtschriebst	33	rechtschriebt	34	rechtschrieb	35	rechtschrieben	42	rechtschriebe	43	rechtschrieben	44	rechtschriebest	45	rechtschriebet	46	rechtschriebe	47	rechtschrieben	51	rechtzuschreiben	53	rechtgeschrieben
reinfizieren	0	reinfiziere	1	reinfizieren	2	reinfizierst	3	reinfiziert	4	reinfiziert	5	reinfizieren	6	reinfizierte	7	reinfizierten	8	reinfiziertest	9	reinfiziertet	10	reinfizierte	11	reinfizierten	12	reinfiziere	13	reinfizieren	14	reinfizierest	15	reinfizieret	16	reinfiziere	17	reinfizieren	18	reinfizierte	19	reinfizierten	20	reinfiziertest	21	reinfiziertet	22	reinfizierte	23	reinfizierten	48	reinfizier	49	reinfiziert	53	reinfiziert
reinhauen	53	reingehaut
reinhängen	6	hängte rein	7	hängten rein	8	hängtest rein	9	hängtet rein	10	hängte rein	11	hängten rein	18	hängte rein	19	hängten rein	20	hängtest rein	21	hängtet rein	22	hängte rein	23	hängten rein	30	reinhängte	31	reinhängten	32	reinhängtest	33	reinhängtet	34	reinhängte	35	reinhängten	42	reinhängte	43	reinhängten	44	reinhängtest	45	reinhängtet	46	reinhängte	47	reinhängten	53	reingehängt
reinstitutionalisieren	0	reinstitutionalisiere	1	reinstitutionalisieren	2	reinstitutionalisierst	3	reinstitutionalisiert	4	reinstitutionalisiert	5	reinstitutionalisieren	6	reinstitutionalisierte	7	reinstitutionalisierten	8	reinstitutionalisiertest	9	reinstitutionalisiertet	10	reinstitutionalisierte	11	reinstitutionalisierten	12	reinstitutionalisiere	13	reinstitutionalisieren	14	reinstitutionalisierest	15	reinstitutionalisieret	16	reinstitutionalisiere	17	reinstitutionalisieren	18	reinstitutionalisierte	19	reinstitutionalisierten	20	reinstitutionalisiertest	21	reinstitutionalisiertet	22	reinstitutionalisierte	23	reinstitutionalisierten	48	reinstitutionalisier	49	reinstitutionalisiert	53	reinstitutionalisiert
reinwaschen	2	waschst rein	4	wascht rein	6	waschte rein	7	waschten rein	8	waschtest rein	9	waschtet rein	10	waschte rein	11	waschten rein	18	waschte rein	19	waschten rein	20	waschtest rein	21	waschtet rein	22	waschte rein	23	waschten rein	26	reinwaschst	28	reinwascht	30	reinwaschte	31	reinwaschten	32	reinwaschtest	33	reinwaschtet	34	reinwaschte	35	reinwaschten	42	reinwaschte	43	reinwaschten	44	reinwaschtest	45	reinwaschtet	46	reinwaschte	47	reinwaschten	53	reingewascht
reiten	verb_pret	ritt- like trinken	verb_pret_3_sg	ritt- like heißen
rufen	participle_past	rufen- like machen	subj2	rief- like trinken	verb_pret	rief- like trinken	verb_pret_3_sg	rief- like heißen	verb_subj2	riefe- like machen
rumalbern	51	rumzualbern	53	rumgealbert
rückbesinnen	51	rückzubesinnen	53	rückbesonnen
rücküberweisen	51	rückzuüberweisen
saufen	participle_past	soffen- like machen	subj2	söff- like trinken	verb_pret	soff- like trinken	verb_pret_3_sg	soff- like heißen	verb_subj2	söffe- like machen
saugen	subj2	sög- like trinken	verb_subj2	söge- like machen	6	saugte	7	saugten	8	saugtest	9	saugtet	10	saugte	11	saugten
schaffen	participle_past	schaffen- like machen	subj2	schüf- like trinken	verb_pret	schuf- like trinken	verb_pret_3_sg	schuf- like heißen	verb_subj2	schüfe- like machen
scheckiglachen	participle_past	scheckiggelacht- like kassieren	pl	lacht scheckig- like sein	verb_pres_1_pl	lachen scheckig- like machen	0	lache scheckig	12	lache scheckig	14	lachest scheckig	15	lachet scheckig	20	lachtest scheckig	25	scheckiglachen	29	scheckiglachen	37	scheckiglachen	41	scheckiglachen	48	lach scheckig	51	scheckigzulachen
schelten	participle_past	scholten- like machen	verb_pres_3_sg	schil- like machen	2	schiltst	26	schiltst
scheren	sg	scher- like machen	verb_pres_3_sg	scher- like machen
schinden	subj2	schünd- like trinken	verb_pret	schund- like trinken	verb_pret_3_sg	schund- like heißen	verb_subj2	schünde- like machen
schlafen	verb_pres_3_sg	schläf- like machen	verb_pret	schlief- like trinken	verb_pret_3_sg	schlief- like heißen
schmelzen	8	schmolzest	32	schmolzest
schneiden	participle_past	schnitten- like machen	subj2	schnitt- like trinken	verb_pret	schnitt- like trinken	verb_pret_3_sg	schnitt- like heißen	verb_subj2	schnitte- like machen
schneyden	participle_past	schnitten- like machen	subj2	schnitt- like trinken	verb_pret	schnitt- like trinken	verb_pret_3_sg	schnitt- like heißen	verb_subj2	schnitte- like machen
schwimmen	verb_pret_3_sg	schwamm- like heißen	19	schwämmen	23	schwämmen
schwören	participle_past	schworen- like machen	subj2	schwör- like trinken	verb_pret	schwor- like trinken	verb_pret_3_sg	schwor- like heißen	verb_subj2	schwöre- like machen
seilspringen	participle_past	seilgesprungen- like kassieren	pl	springt seil- like sein	verb_pres_1_pl	springen seil- like machen	0	springe seil	6	sprang seil	12	springe seil	14	springest seil	15	springet seil	18	spränge seil	19	sprängen seil	20	sprängest seil	23	sprängen seil	25	seilspringen	29	seilspringen	37	seilspringen	41	seilspringen	48	spring seil	51	seilzuspringen
sein	participle_past	wesen- like machen	pl	seid- like sein	sg	bin- like dürfen	subj2	wär- like trinken	verb_pres_1_pl	sei- like gaberln	verb_pres_3_sg	bi- like machen	verb_pret	war- like trinken	verb_pret_3_sg	war- like heißen	verb_subj2	wäre- like machen	1	sind	4	ist	5	sind	15	seiet	20	wärst	21	wärt	27	seid	28	ist	37	seien	39	seiet	41	seien	44	wärst	45	wärt	52	seiend
sieden	participle_past	sotten- like machen	subj2	sött- like trinken	verb_pret	sott- like trinken	verb_pret_3_sg	sott- like heißen	verb_subj2	sötte- like machen
sitzen	participle_past	sessen- like machen	subj2	säß- like trinken	verb_pret	saß- like schmeißen	verb_pret_3_sg	saß- like schmeißen	verb_subj2	säße- like machen
sollen	sg	soll- like sein	verb_pres_3_sg	soll- like halten
sonderkündigen	participle_past	sondergekündigt- like kassieren	pl	kündigt sonder- like sein	verb_pres_1_pl	kündigen sonder- like machen	0	kündige sonder	12	kündige sonder	14	kündigest sonder	15	kündiget sonder	20	kündigtest sonder	25	sonderkündigen	29	sonderkündigen	37	sonderkündigen	41	sonderkündigen	48	kündig sonder	51	sonderzukündigen
spalten	participle_past	spalten- like machen
stehen	participle_past	standen- like machen
stehlen	participle_past	stohlen- like machen
stosslüften	53	stossgelüftet
stoßlüften	53	stoßgelüftet
streiten	verb_pret	stritt- like trinken	verb_pret_3_sg	stritt- like heißen
stummschalten	participle_past	stummgeschaltet- like kassieren	pl	schaltet stumm- like sein	verb_pres_1_pl	schalten stumm- like machen	0	schalte stumm	2	schaltest stumm	7	schalteten stumm	8	schaltetest stumm	12	schalte stumm	14	schaltest stumm	20	schaltetest stumm	21	schaltetet stumm	25	stummschalten	29	stummschalten	37	stummschalten	41	stummschalten	48	schalt stumm	51	stummzuschalten
thun	participle_past	than- like machen	subj2	thät- like trinken	verb_pret	that- like trinken	verb_pret_3_sg	that- like heißen	verb_subj2	thäte- like machen	52	thuend
thüren	participle_past	thurst- like machen	subj2	thurst- like trinken	verb_pret	thurst- like trinken	verb_pret_3_sg	thurste- like machen	verb_subj2	thurste- like machen
treffen	participle_past	troffen- like machen	subj2	träf- like trinken	verb_pret	traf- like trinken	verb_pret_3_sg	traf- like heißen	verb_subj2	träfe- like machen
treten	2	trittst	4	tritt	26	trittst	28	tritt	48	tritt
triefen	participle_past	troffen- like machen	subj2	tröff- like trinken	verb_pret	troff- like trinken	verb_pret_3_sg	troff- like heißen	verb_subj2	tröffe- like machen
trockenschleudern	0	schleudre trocken	1	schleudern trocken	2	schleuderst trocken	3	schleudert trocken	7	schleuderten trocken	8	schleudertest trocken	12	schleudere trocken	13	schleudern trocken	14	schleuderest trocken	17	schleudern trocken	20	schleudertest trocken	25	trockenschleudern	29	trockenschleudern	37	trockenschleudern	41	trockenschleudern	48	schleudre trocken	51	trockenzuschleudern	53	trockengeschleudert
trügen	participle_past	trogen- like machen	subj2	trög- like trinken	verb_pret	trog- like trinken	verb_pret_3_sg	trog- like heißen	verb_subj2	tröge- like machen
tun	participle_past	tan- like machen	subj2	tät- like trinken	verb_pret	tat- like trinken	verb_pret_3_sg	tat- like heißen	verb_subj2	täte- like machen	52	tuend
umarbeiten	53	umgearbeitet
umbenennen	51	umzubenennen
umeinanderstehen	participle_past	umeinandergestanden- like kassieren	pl	steht umeinander- like sein	verb_pres_1_pl	stehen umeinander- like machen	0	stehe umeinander	6	stand umeinander	9	standet umeinander	12	stehe umeinander	14	stehest umeinander	15	stehet umeinander	18	stände umeinander	19	ständen umeinander	20	ständest umeinander	23	ständen umeinander	25	umeinanderstehen	29	umeinanderstehen	37	umeinanderstehen	41	umeinanderstehen	48	steh umeinander	51	umeinanderzustehen
umerziehen	51	umzuerziehen
umgestalten	51	umzugestalten
umgewöhnen	51	umzugewöhnen
umherbewegen	1	bewegen umher	2	bewegst umher	4	bewegt umher	5	bewegen umher	6	bewegte umher	7	bewegten umher	8	bewegtest umher	9	bewegtet umher	10	bewegte umher	11	bewegten umher	12	bewege umher	14	bewegest umher	15	beweget umher	16	bewege umher	18	bewegte umher	19	bewegten umher	20	bewegtest umher	21	bewegtet umher	22	bewegte umher	23	bewegten umher	24	umherbewege	25	umherbewegen	26	umherbewegst	27	umherbewegt	28	umherbewegt	29	umherbewegen	30	umherbewegte	31	umherbewegten	32	umherbewegtest	33	umherbewegtet	34	umherbewegte	35	umherbewegten	36	umherbewege	37	umherbewegen	38	umherbewegest	39	umherbeweget	40	umherbewege	41	umherbewegen	42	umherbewegte	43	umherbewegten	44	umherbewegtest	45	umherbewegtet	46	umherbewegte	47	umherbewegten	48	beweg umher	50	umherbewegen	51	umherzubewegen	52	umherbewegend	53	umherbewegt
umhinkönnen	participle_past	umhingekonnt- like kassieren	verb_pres_1_pl	können umhin- like machen	verb_pres_3_sg	umhinkann- like halten	verb_pret	konnten umhi- like machen	verb_pret_3_sg	umhinkonnte- like machen	verb_subj2	könnten umhi- like machen	0	kann umhin	2	kannst umhin	3	könnt umhin	4	kann umhin	6	konnte umhin	8	konntest umhin	9	konntet umhin	10	konnte umhin	12	könne umhin	14	könnest umhin	20	könntest umhin	21	könntet umhin	24	umhinkann	25	umhinkönnen	29	umhinkönnen	37	umhinkönnen	41	umhinkönnen	51	umhinzukönnen
umschmelzen	8	umschmolzest	32	umschmolzest	53	umgeschmolzen
umverteilen	51	umzuverteilen
umwenden	6	wandte um	7	wandten um	8	wandtest um	9	wandtet um	10	wandte um	11	wandten um	18	wandte um	19	wandten um	20	wandtest um	21	wandtet um	22	wandte um	23	wandten um	30	umwandte	31	umwandten	32	umwandtest	33	umwandtet	34	umwandte	35	umwandten	42	umwandte	43	umwandten	44	umwandtest	45	umwandtet	46	umwandte	47	umwandten	53	umgewandt
unterschreiten	8	unterschrittest	9	unterschrittet	32	unterschrittest	33	unterschrittet
untervermieten	51	unterzuvermieten
updaten	51	zu updaten
verachtfachen	53	verachtfacht
veranlagen	0	veranlage	1	veranlagen	2	veranlagst	3	veranlagt	4	veranlagt	5	veranlagen	6	veranlagte	7	veranlagten	8	veranlagtest	9	veranlagtet	10	veranlagte	11	veranlagten	12	veranlage	13	veranlagen	14	veranlagest	15	veranlaget	16	veranlage	17	veranlagen	18	veranlagte	19	veranlagten	20	veranlagtest	21	veranlagtet	22	veranlagte	23	veranlagten	48	veranlag	49	veranlagt	53	veranlagt
veranschaulichen	0	veranschauliche	1	veranschaulichen	2	veranschaulichst	3	veranschaulicht	4	veranschaulicht	5	veranschaulichen	6	veranschaulichte	7	veranschaulichten	8	veranschaulichtest	9	veranschaulichtet	10	veranschaulichte	11	veranschaulichten	12	veranschauliche	13	veranschaulichen	14	veranschaulichest	15	veranschaulichet	16	veranschauliche	17	veranschaulichen	18	veranschaulichte	19	veranschaulichten	20	veranschaulichtest	21	veranschaulichtet	22	veranschaulichte	23	veranschaulichten	48	veranschaulich	49	veranschaulicht	53	veranschaulicht
veranstalten	0	veranstalte	1	veranstalten	2	veranstaltest	3	veranstaltet	4	veranstaltet	5	veranstalten	6	veranstaltete	7	veranstalteten	8	veranstaltetest	9	veranstaltetet	10	veranstaltete	11	veranstalteten	12	veranstalte	13	veranstalten	14	veranstaltest	15	veranstaltet	16	veranstalte	17	veranstalten	18	veranstaltete	19	veranstalteten	20	veranstaltetest	21	veranstaltetet	22	veranstaltete	23	veranstalteten	48	veranstalt	49	veranstaltet	53	veranstaltet
verausgaben	0	verausgabe	1	verausgaben	2	verausgabst	3	verausgabt	4	verausgabt	5	verausgaben	6	verausgabte	7	verausgabten	8	verausgabtest	9	verausgabtet	10	verausgabte	11	verausgabten	12	verausgabe	13	verausgaben	14	verausgabest	15	verausgabet	16	verausgabe	17	verausgaben	18	verausgabte	19	verausgabten	20	verausgabtest	21	verausgabtet	22	verausgabte	23	verausgabten	48	verausgab	49	verausgabt	53	verausgabt
verbleichen	53	verblichen
verderben	2	verdirbst	4	verdirbt	6	verdarb	7	verdarben	8	verdarbst	9	verdarbt	10	verdarb	11	verdarben	18	verdürbe	19	verdürben	20	verdürbest	21	verdürbet	22	verdürbe	23	verdürben	26	verdirbst	28	verdirbt	30	verdarb	31	verdarben	32	verdarbst	33	verdarbt	34	verdarb	35	verdarben	42	verdürbe	43	verdürben	44	verdürbest	45	verdürbet	46	verdürbe	47	verdürben	48	verdirb	53	verdorben
vereinbaren	0	vereinbare	1	vereinbaren	2	vereinbarst	3	vereinbart	4	vereinbart	5	vereinbaren	6	vereinbarte	7	vereinbarten	8	vereinbartest	9	vereinbartet	10	vereinbarte	11	vereinbarten	12	vereinbare	13	vereinbaren	14	vereinbarest	15	vereinbaret	16	vereinbare	17	vereinbaren	18	vereinbarte	19	vereinbarten	20	vereinbartest	21	vereinbartet	22	vereinbarte	23	vereinbarten	48	vereinbar	49	vereinbart	53	vereinbart
vereinfachen	0	vereinfache	1	vereinfachen	2	vereinfachst	3	vereinfacht	4	vereinfacht	5	vereinfachen	6	vereinfachte	7	vereinfachten	8	vereinfachtest	9	vereinfachtet	10	vereinfachte	11	vereinfachten	12	vereinfache	13	vereinfachen	14	vereinfachest	15	vereinfachet	16	vereinfache	17	vereinfachen	18	vereinfachte	19	vereinfachten	20	vereinfachtest	21	vereinfachtet	22	vereinfachte	23	vereinfachten	48	vereinfach	49	vereinfacht	53	vereinfacht
vereinsamen	0	vereinsame	1	vereinsamen	2	vereinsamst	3	vereinsamt	4	vereinsamt	5	vereinsamen	6	vereinsamte	7	vereinsamten	8	vereinsamtest	9	vereinsamtet	10	vereinsamte	11	vereinsamten	12	vereinsame	13	vereinsamen	14	vereinsamest	15	vereinsamet	16	vereinsame	17	vereinsamen	18	vereinsamte	19	vereinsamten	20	vereinsamtest	21	vereinsamtet	22	vereinsamte	23	vereinsamten	48	vereinsam	49	vereinsamt	53	vereinsamt
vereinzeln	0	vereinzle	1	vereinzeln	2	vereinzelst	3	vereinzelt	4	vereinzelt	5	vereinzeln	6	vereinzelte	7	vereinzelten	8	vereinzeltest	9	vereinzeltet	10	vereinzelte	11	vereinzelten	12	vereinzele	13	vereinzeln	14	vereinzelest	15	vereinzelet	16	vereinzele	17	vereinzeln	18	vereinzelte	19	vereinzelten	20	vereinzeltest	21	vereinzeltet	22	vereinzelte	23	vereinzelten	48	vereinzle	49	vereinzelt	53	vereinzelt
verfechten	2	verfichtst	26	verfichtst
verflechten	2	verflichtst	26	verflichtst
vergessen	53	vergessen
verheimlichen	0	verheimliche	1	verheimlichen	2	verheimlichst	3	verheimlicht	4	verheimlicht	5	verheimlichen	6	verheimlichte	7	verheimlichten	8	verheimlichtest	9	verheimlichtet	10	verheimlichte	11	verheimlichten	12	verheimliche	13	verheimlichen	14	verheimlichest	15	verheimlichet	16	verheimliche	17	verheimlichen	18	verheimlichte	19	verheimlichten	20	verheimlichtest	21	verheimlichtet	22	verheimlichte	23	verheimlichten	48	verheimlich	49	verheimlicht	53	verheimlicht
verherrlichen	0	verherrliche	1	verherrlichen	2	verherrlichst	3	verherrlicht	4	verherrlicht	5	verherrlichen	6	verherrlichte	7	verherrlichten	8	verherrlichtest	9	verherrlichtet	10	verherrlichte	11	verherrlichten	12	verherrliche	13	verherrlichen	14	verherrlichest	15	verherrlichet	16	verherrliche	17	verherrlichen	18	verherrlichte	19	verherrlichten	20	verherrlichtest	21	verherrlichtet	22	verherrlichte	23	verherrlichten	48	verherrlich	49	verherrlicht	53	verherrlicht
verinnerlichen	0	verinnerliche	1	verinnerlichen	2	verinnerlichst	3	verinnerlicht	4	verinnerlicht	5	verinnerlichen	6	verinnerlichte	7	verinnerlichten	8	verinnerlichtest	9	verinnerlichtet	10	verinnerlichte	11	verinnerlichten	12	verinnerliche	13	verinnerlichen	14	verinnerlichest	15	verinnerlichet	16	verinnerliche	17	verinnerlichen	18	verinnerlichte	19	verinnerlichten	20	verinnerlichtest	21	verinnerlichtet	22	verinnerlichte	23	verinnerlichten	48	verinnerlich	49	verinnerlicht	53	verinnerlicht
verkleinern	0	verkleinre	1	verkleinern	2	verkleinerst	3	verkleinert	4	verkleinert	5	verkleinern	6	verkleinerte	7	verkleinerten	8	verkleinertest	9	verkleinertet	10	verkleinerte	11	verkleinerten	12	verkleinere	13	verkleinern	14	verkleinerest	15	verkleineret	16	verkleinere	17	verkleinern	18	verkleinerte	19	verkleinerten	20	verkleinertest	21	verkleinertet	22	verkleinerte	23	verkleinerten	24	verkleinre	37	verkleinern	41	verkleinern	48	verkleinre	49	verkleinert	53	verkleinert
verlangsamen	53	verlangsamt
vermahlen	53	vermahlen
vermasseln	0	vermassle	13	vermasseln	17	vermasseln	24	vermassle	37	vermasseln	41	vermasseln	48	vermassle
vermitteln	0	vermittle	1	vermitteln	2	vermittelst	3	vermittelt	4	vermittelt	5	vermitteln	6	vermittelte	7	vermittelten	8	vermitteltest	9	vermitteltet	10	vermittelte	11	vermittelten	12	vermittele	13	vermitteln	14	vermittelest	15	vermittelet	16	vermittele	17	vermitteln	18	vermittelte	19	vermittelten	20	vermitteltest	21	vermitteltet	22	vermittelte	23	vermittelten	48	vermittle	49	vermittelt	53	vermittelt
vernachlässigen	0	vernachlässige	1	vernachlässigen	2	vernachlässigst	3	vernachlässigt	4	vernachlässigt	5	vernachlässigen	6	vernachlässigte	7	vernachlässigten	8	vernachlässigtest	9	vernachlässigtet	10	vernachlässigte	11	vernachlässigten	12	vernachlässige	13	vernachlässigen	14	vernachlässigest	15	vernachlässiget	16	vernachlässige	17	vernachlässigen	18	vernachlässigte	19	vernachlässigten	20	vernachlässigtest	21	vernachlässigtet	22	vernachlässigte	23	vernachlässigten	48	vernachlässig	49	vernachlässigt	53	vernachlässigt
verrinnen	53	verronnen
verschaffen	6	verschaffte	7	verschafften	8	verschafftest	9	verschafftet	10	verschaffte	11	verschafften	18	verschaffte	19	verschafften	20	verschafftest	21	verschafftet	22	verschaffte	23	verschafften	30	verschaffte	31	verschafften	32	verschafftest	33	verschafftet	34	verschaffte	35	verschafften	42	verschaffte	43	verschafften	44	verschafftest	45	verschafftet	46	verschaffte	47	verschafften	53	verschafft
verschanzen	0	verschanze	1	verschanzen	2	verschanzt	3	verschanzt	4	verschanzt	5	verschanzen	6	verschanzte	7	verschanzten	8	verschanztest	9	verschanztet	10	verschanzte	11	verschanzten	12	verschanze	13	verschanzen	14	verschanzest	15	verschanzet	16	verschanze	17	verschanzen	18	verschanzte	19	verschanzten	20	verschanztest	21	verschanztet	22	verschanzte	23	verschanzten	48	verschanz	49	verschanzt	53	verschanzt
verscheißen	6	verschiss	7	verschissen	8	verschissest	9	verschisst	10	verschiss	11	verschissen	18	verschisse	19	verschissen	20	verschissest	21	verschisset	22	verschisse	23	verschissen	30	verschiss	31	verschissen	32	verschissest	33	verschisst	34	verschiss	35	verschissen	42	verschisse	43	verschissen	44	verschissest	45	verschisset	46	verschisse	47	verschissen	53	verschissen
verschiessen	6	verschoss	7	verschossen	8	verschossest	9	verschosst	10	verschoss	11	verschossen	18	verschösse	19	verschössen	20	verschössest	21	verschösset	22	verschösse	23	verschössen	30	verschoss	31	verschossen	32	verschossest	33	verschosst	34	verschoss	35	verschossen	42	verschösse	43	verschössen	44	verschössest	45	verschösset	46	verschösse	47	verschössen	53	verschossen
verschießen	6	verschoss	7	verschossen	8	verschossest	9	verschosst	10	verschoss	11	verschossen	18	verschösse	19	verschössen	20	verschössest	21	verschösset	22	verschösse	23	verschössen	30	verschoss	31	verschossen	32	verschossest	33	verschosst	34	verschoss	35	verschossen	42	verschösse	43	verschössen	44	verschössest	45	verschösset	46	verschösse	47	verschössen	53	verschossen
verschreien	6	verschrie	7	verschrien	8	verschriest	9	verschriet	10	verschrie	11	verschrien	18	verschrie	19	verschrien	20	verschriest	21	verschriet	22	verschrie	23	verschrien	30	verschrie	31	verschrien	32	verschriest	33	verschriet	34	verschrie	35	verschrien	42	verschrie	43	verschrien	44	verschriest	45	verschriet	46	verschrie	47	verschrien	53	verschrien
versenden	participle_past	versandt- like kassieren	subj2	versandt- like trinken	verb_pret	versandt- like trinken	verb_pret_3_sg	versandte- like machen	verb_subj2	versandte- like machen
verstoßen	2	verstößtst	26	verstößtst	53	verstoßen
vertauschen	0	vertausche	1	vertauschen	2	vertauschst	3	vertauscht	4	vertauscht	5	vertauschen	6	vertauschte	7	vertauschten	8	vertauschtest	9	vertauschtet	10	vertauschte	11	vertauschten	12	vertausche	13	vertauschen	14	vertauschest	15	vertauschet	16	vertausche	17	vertauschen	18	vertauschte	19	vertauschten	20	vertauschtest	21	vertauschtet	22	vertauschte	23	vertauschten	48	vertausch	49	vertauscht	53	vertauscht
vervollkommnen	0	vervollkommne	1	vervollkommnen	2	vervollkommnest	3	vervollkommnet	4	vervollkommnet	5	vervollkommnen	6	vervollkommnete	7	vervollkommneten	8	vervollkommnetest	9	vervollkommnetet	10	vervollkommnete	11	vervollkommneten	12	vervollkommne	13	vervollkommnen	14	vervollkommnest	15	vervollkommnet	16	vervollkommne	17	vervollkommnen	18	vervollkommnete	19	vervollkommneten	20	vervollkommnetest	21	vervollkommnetet	22	vervollkommnete	23	vervollkommneten	48	vervollkommne	49	vervollkommnet
vervollständigen	0	vervollständige	1	vervollständigen	2	vervollständigst	3	vervollständigt	4	vervollständigt	5	vervollständigen	6	vervollständigte	7	vervollständigten	8	vervollständigtest	9	vervollständigtet	10	vervollständigte	11	vervollständigten	12	vervollständige	13	vervollständigen	14	vervollständigest	15	vervollständiget	16	vervollständige	17	vervollständigen	18	vervollständigte	19	vervollständigten	20	vervollständigtest	21	vervollständigtet	22	vervollständigte	23	vervollständigten	48	vervollständig	49	vervollständigt	53	vervollständigt
verübeln	0	verüble	13	verübeln	17	verübeln	24	verüble	37	verübeln	41	verübeln	48	verüble
vierteilen	53	viergeteilt
vorankündigen	53	vorangekündigt
voranschreiten	7	schritten voran	8	schrittest voran	9	schrittet voran	11	schritten voran	19	schritten voran	23	schritten voran	32	voranschrittest	33	voranschrittet
vorausreisen	0	reise voraus	1	reisen voraus	2	reist voraus	3	reist voraus	4	reist voraus	5	reisen voraus	6	reiste voraus	7	reisten voraus	8	reistest voraus	9	reistet voraus	10	reiste voraus	11	reisten voraus	12	reise voraus	13	reisen voraus	14	reisest voraus	15	reiset voraus	16	reise voraus	17	reisen voraus	18	reiste voraus	19	reisten voraus	20	reistest voraus	21	reistet voraus	22	reiste voraus	23	reisten voraus	25	vorausreisen	29	vorausreisen	37	vorausreisen	41	vorausreisen	48	reis voraus	49	reist voraus	51	vorauszureisen	53	vorausgereist
voraussenden	0	sende voraus	1	senden voraus	2	sendest voraus	3	sendet voraus	4	sendet voraus	5	senden voraus	6	sendete voraus	7	sendeten voraus	8	sendetest voraus	9	sendetet voraus	10	sendete voraus	11	sendeten voraus	12	sende voraus	13	senden voraus	14	sendest voraus	15	sendet voraus	16	sende voraus	17	senden voraus	18	sendete voraus	19	sendeten voraus	20	sendetest voraus	21	sendetet voraus	22	sendete voraus	23	sendeten voraus	25	voraussenden	29	voraussenden	30	voraussendete	31	voraussendeten	32	voraussendetest	33	voraussendetet	34	voraussendete	35	voraussendeten	37	voraussenden	41	voraussenden	42	voraussendete	43	voraussendeten	44	voraussendetest	45	voraussendetet	46	voraussendete	47	voraussendeten	48	send voraus	49	sendet voraus	53	vorausgesendet
vorbehalten	51	vorzubehalten
vorbehandeln	51	vorzubehandeln
vorbestellen	51	vorzubestellen
vorenthalten	51	vorzuenthalten
vorherberechnen	51	vorherzuberechnen
vorherbestimmen	51	vorherzubestimmen
vorherrschen	0	herrsche vor	1	herrschen vor	2	herrschst vor	3	herrscht vor	4	herrscht vor	5	herrschen vor	6	herrschte vor	7	herrschten vor	8	herrschtest vor	9	herrschtet vor	10	herrschte vor	11	herrschten vor	12	herrsche vor	13	herrschen vor	14	herrschest vor	15	herrschet vor	16	herrsche vor	17	herrschen vor	18	herrschte vor	19	herrschten vor	20	herrschtest vor	21	herrschtet vor	22	herrschte vor	23	herrschten vor	25	vorherrschen	29	vorherrschen	37	vorherrschen	41	vorherrschen	48	herrsch vor	49	herrscht vor	51	vorzuherrschen	53	vorgeherrscht
vorhängen	6	hängte vor	7	hängten vor	8	hängtest vor	9	hängtet vor	10	hängte vor	11	hängten vor	18	hängte vor	19	hängten vor	20	hängtest vor	21	hängtet vor	22	hängte vor	23	hängten vor	30	vorhängte	31	vorhängten	32	vorhängtest	33	vorhängtet	34	vorhängte	35	vorhängten	42	vorhängte	43	vorhängten	44	vorhängtest	45	vorhängtet	46	vorhängte	47	vorhängten	53	vorgehängt
vornüberbeugen	participle_past	vornübergebeugt- like kassieren	pl	beugt vornüber- like sein	verb_pres_1_pl	beugen vornüber- like machen	0	beuge vornüber	12	beuge vornüber	14	beugest vornüber	15	beuget vornüber	20	beugtest vornüber	25	vornüberbeugen	29	vornüberbeugen	37	vornüberbeugen	41	vornüberbeugen	48	beug vornüber	51	vornüberzubeugen
vorstossen	6	stieß vor	7	stießen vor	8	stießest vor	9	stießt vor	10	stieß vor	11	stießen vor	18	stieße vor	19	stießen vor	20	stießest vor	21	stießet vor	22	stieße vor	23	stießen vor	30	vorstieß	31	vorstießen	32	vorstießest	33	vorstießt	34	vorstieß	35	vorstießen	42	vorstieße	43	vorstießen	44	vorstießest	45	vorstießet	46	vorstieße	47	vorstießen
vortrinken	6	trank vor	7	tranken vor	8	trankst vor	9	trankt vor	10	trank vor	11	tranken vor	18	tranke vor	19	tranken vor	20	trankest vor	21	tranket vor	22	tranke vor	23	tranken vor	42	vortranke	43	vortranken	44	vortrankest	45	vortranket	46	vortranke	47	vortranken
vorverlegen	51	vorzuverlegen
vorverzinnen	51	vorzuverzinnen
wachsen	8	wuchsest	32	wuchsest
wahrsagen	51	zu wahrsagen
wechselwirken	53	wechselgewirkt
wegbefördern	51	wegzubefördern
wegerklären	51	wegzuerklären
wegschaffen	6	schaffte weg	7	schafften weg	8	schafftest weg	9	schafftet weg	10	schaffte weg	11	schafften weg	18	schaffte weg	19	schafften weg	20	schafftest weg	21	schafftet weg	22	schaffte weg	23	schafften weg	30	wegschaffte	31	wegschafften	32	wegschafftest	33	wegschafftet	34	wegschaffte	35	wegschafften	42	wegschaffte	43	wegschafften	44	wegschafftest	45	wegschafftet	46	wegschaffte	47	wegschafften	53	weggeschafft
wegschleifen	6	schleifte weg	7	schleiften weg	8	schleiftest weg	9	schleiftet weg	10	schleifte weg	11	schleiften weg	18	schleifte weg	19	schleiften weg	20	schleiftest weg	21	schleiftet weg	22	schleifte weg	23	schleiften weg	30	wegschleifte	31	wegschleiften	32	wegschleiftest	33	wegschleiftet	34	wegschleifte	35	wegschleiften	42	wegschleifte	43	wegschleiften	44	wegschleiftest	45	wegschleiftet	46	wegschleifte	47	wegschleiften	53	weggeschleift
wegwenden	6	wandte weg	7	wandten weg	8	wandtest weg	9	wandtet weg	10	wandte weg	11	wandten weg	18	wandte weg	19	wandten weg	20	wandtest weg	21	wandtet weg	22	wandte weg	23	wandten weg	30	wegwandte	31	wegwandten	32	wegwandtest	33	wegwandtet	34	wegwandte	35	wegwandten	42	wegwandte	43	wegwandten	44	wegwandtest	45	wegwandtet	46	wegwandte	47	wegwandten	53	weggewandt
weisen	verb_pret	wies- like schmeißen	verb_pret_3_sg	wies- like schmeißen
weiterbestehen	51	weiterzubestehen
weiterentwickeln	51	weiterzuentwickeln
weiterreisen	51	weiterzureisen	53	weitergereist
weiterverarbeiten	51	weiterzuverarbeiten
weiterverbreiten	51	weiterzuverbreiten
weiterverkaufen	51	weiterzuverkaufen
weiterverschenken	51	weiterzuverschenken
werden	sg	werd- like machen	verb_pres_3_sg	wir- like machen	verb_pret	wurd- like trinken	verb_pret_3_sg	wurde- like machen	4	wird	19	würden	23	würden	28	wird
wertschätzen	51	zu wertschätzen	53	wertgeschätzt
wiederaufbauen	participle_past	wiederaufgebaut- like kassieren	pl	baut wieder auf- like sein	verb_pres_1_pl	bauen wieder auf- like machen	0	baue wieder auf	9	bautet wieder auf	12	baue wieder auf	15	bauet wieder auf	18	baute wieder auf	20	bautest wieder auf	25	wiederaufbauen	29	wiederaufbauen	37	wiederaufbauen	41	wiederaufbauen	48	bau wieder auf	51	wiederaufzubauen
wiederauferstehen	pl	ersteht wieder auf- like sein	verb_pres_1_pl	erstehen wieder auf- like machen	0	erstehe wieder auf	6	erstand wieder auf	9	erstandet wieder auf	12	erstehe wieder auf	15	erstehet wieder auf	18	erstände wieder auf	19	erständen wieder auf	20	erständest wieder auf	23	erständen wieder auf	25	wiederauferstehen	29	wiederauferstehen	37	wiederauferstehen	41	wiederauferstehen	48	ersteh wieder auf	51	wiederaufzuerstehen
wiederaufleben	participle_past	wiederaufgelebt- like kassieren	pl	lebt wiederauf- like sein	verb_pres_1_pl	leben wiederauf- like machen	0	lebe wiederauf	12	lebe wiederauf	14	lebest wiederauf	15	lebet wiederauf	20	lebtest wiederauf	25	wiederaufleben	29	wiederaufleben	37	wiederaufleben	41	wiederaufleben	48	leb wiederauf	51	wiederaufzuleben
wiederbeleben	51	wiederzubeleben
wiederentdecken	51	wiederzuentdecken
wiedererkennen	51	wiederzuerkennen
wiedererlangen	51	wiederzuerlangen
wiedergutmachen	pl	wieder gut- like altmachen	sg	wieder gut- like altmachen	verb_pres_1_pl	machen wieder gut- like wuzeln	verb_pret	wieder gut- like altmachen	verb_subj2	wieder gut- like altmachen	12	mache wieder gut	14	machest wieder gut	18	machte wieder gut	24	wiedergutmache	25	wiedergutmachen	29	wiedergutmachen	37	wiedergutmachen	41	wiedergutmachen
wiederherstellen	pl	wieder her- like wiederherstellen	verb_pres_1_pl	stellen wieder her- like wuzeln	verb_pret	wieder her- like wiederherstellen	verb_subj2	wieder her- like wiederherstellen	0	stelle wieder her	12	stelle wieder her	14	stellest wieder her	18	stellte wieder her	25	wiederherstellen	29	wiederherstellen	37	wiederherstellen	41	wiederherstellen	48	stell wieder her
wiederverwenden	51	wiederzuverwenden
wiederverwerten	51	wiederzuverwerten
winken	participle_past	wunken- like machen
wissen	participle_past	wusst- like machen	sg	weiß- like sein	subj2	wüsst- like trinken	verb_pres_3_sg	weiß- like halten	verb_pret	wusst- like trinken	verb_pret_3_sg	wusste- like machen	verb_subj2	wüsste- like machen	48	wisse
wollen	sg	will- like sein	verb_pres_3_sg	will- like halten
wundreiben	0	reibe wund	1	reiben wund	2	reibst wund	3	reibt wund	4	reibt wund	5	reiben wund	6	rieb wund	7	rieben wund	8	riebst wund	9	riebt wund	10	rieb wund	11	rieben wund	12	reibe wund	13	reiben wund	14	reibest wund	15	reibet wund	16	reibe wund	17	reiben wund	18	riebe wund	19	rieben wund	20	riebest wund	21	riebet wund	22	riebe wund	23	rieben wund	25	wundreiben	29	wundreiben	37	wundreiben	41	wundreiben	48	reib wund	49	reibt wund
wägen	participle_past	wogen- like machen	subj2	wög- like trinken	verb_pret	wog- like trinken	verb_pret_3_sg	wog- like heißen	verb_subj2	wöge- like machen
wüthen	48	wüth
zerkleinern	0	zerkleinre	1	zerkleinern	2	zerkleinerst	3	zerkleinert	4	zerkleinert	5	zerkleinern	6	zerkleinerte	7	zerkleinerten	8	zerkleinertest	9	zerkleinertet	10	zerkleinerte	11	zerkleinerten	12	zerkleinere	13	zerkleinern	14	zerkleinerest	15	zerkleineret	16	zerkleinere	17	zerkleinern	18	zerkleinerte	19	zerkleinerten	20	zerkleinertest	21	zerkleinertet	22	zerkleinerte	23	zerkleinerten	24	zerkleinre	37	zerkleinern	41	zerkleinern	48	zerkleinre	49	zerkleinert	53	zerkleinert
zermahlen	53	zermahlen
zerrinnen	53	zerronnen
ziehen	participle_past	zogen- like machen
zubewegen	1	bewegen zu	2	bewegst zu	4	bewegt zu	5	bewegen zu	6	bewegte zu	7	bewegten zu	8	bewegtest zu	9	bewegtet zu	10	bewegte zu	11	bewegten zu	12	bewege zu	14	bewegest zu	15	beweget zu	16	bewege zu	18	bewegte zu	19	bewegten zu	20	bewegtest zu	21	bewegtet zu	22	bewegte zu	23	bewegten zu	24	zubewege	25	zubewegen	26	zubewegst	27	zubewegt	28	zubewegt	29	zubewegen	30	zubewegte	31	zubewegten	32	zubewegtest	33	zubewegtet	34	zubewegte	35	zubewegten	36	zubewege	37	zubewegen	38	zubewegest	39	zubeweget	40	zubewege	41	zubewegen	42	zubewegte	43	zubewegten	44	zubewegtest	45	zubewegtet	46	zubewegte	47	zubewegten	48	beweg zu	50	zubewegen	51	zuzubewegen	52	zubewegend	53	zubewegt
zuerkennen	51	zuzuerkennen
zuerteilen	51	zuzuerteilen
zufriedenstellen	pl	zufrieden- like wiederherstellen	verb_pres_1_pl	stellen zufrieden- like wuzeln	verb_pret	zufrieden- like wiederherstellen	verb_subj2	zufrieden- like wiederherstellen	0	stelle zufrieden	12	stelle zufrieden	14	stellest zufrieden	25	zufriedenstellen	29	zufriedenstellen	37	zufriedenstellen	41	zufriedenstellen	48	stell zufrieden
zugehören	51	zuzugehören
zugestehen	51	zuzugestehen
zugrunderichten	participle_past	zugrundegerichtet- like kassieren	pl	richtet zugrunde- like sein	verb_pres_1_pl	richten zugrunde- like machen	0	richte zugrunde	12	richte zugrunde	14	richtest zugrunde	20	richtetest zugrunde	25	zugrunderichten	29	zugrunderichten	37	zugrunderichten	41	zugrunderichten	48	richt zugrunde	51	zugrundezurichten
zureisen	51	zuzureisen	53	zugereist
zurückbekommen	51	zurückzubekommen
zurückerinnern	51	zurückzuerinnern
zurückerobern	0	erobre zurück	13	erobern zurück	17	erobern zurück	24	zurückerobre	37	zurückerobern	41	zurückerobern	48	erobre zurück	51	zurückzuerobern
zurückerstatten	51	zurückzuerstatten
zurückgewinnen	51	zurückzugewinnen
zurückreisen	51	zurückzureisen	53	zurückgereist
zurückverfolgen	51	zurückzuverfolgen
zurückversetzen	51	zurückzuversetzen
zurückwenden	6	wandte zurück	7	wandten zurück	8	wandtest zurück	9	wandtet zurück	10	wandte zurück	11	wandten zurück	18	wandte zurück	19	wandten zurück	20	wandtest zurück	21	wandtet zurück	22	wandte zurück	23	wandten zurück	30	zurückwandte	31	zurückwandten	32	zurückwandtest	33	zurückwandtet	34	zurückwandte	35	zurückwandten	42	zurückwandte	43	zurückwandten	44	zurückwandtest	45	zurückwandtet	46	zurückwandte	47	zurückwandten	53	zurückgewandt
zusammengehören	51	zusammenzugehören
zusammenhauen	53	zusammengehaut
zusammenhelfen	2	hilftst zusammen	18	halfe zusammen	19	halfen zusammen	20	halfest zusammen	21	halfet zusammen	22	halfe zusammen	23	halfen zusammen	26	zusammenhilftst	42	zusammenhalfe	43	zusammenhalfen	44	zusammenhalfest	45	zusammenhalfet	46	zusammenhalfe	47	zusammenhalfen	48	hilft zusammen
zusammenspinnen	6	spinnte zusammen	7	spinnten zusammen	8	spinntest zusammen	9	spinntet zusammen	10	spinnte zusammen	11	spinnten zusammen	18	spinnte zusammen	19	spinnten zusammen	20	spinntest zusammen	21	spinntet zusammen	22	spinnte zusammen	23	spinnten zusammen	30	zusammenspinnte	31	zusammenspinnten	32	zusammenspinntest	33	zusammenspinntet	34	zusammenspinnte	35	zusammenspinnten	42	zusammenspinnte	43	zusammenspinnten	44	zusammenspinntest	45	zusammenspinntet	46	zusammenspinnte	47	zusammenspinnten	53	zusammengespinnt
zuteilwerden	participle_past	zuteilgeworden- like kassieren	pl	werdet zuteil- like sein	verb_pres_1_pl	werden zuteil- like machen	verb_pres_3_sg	zuteilwir- like machen	verb_pret_3_sg	zuteilwurde- like machen	0	werde zuteil	2	wirst zuteil	4	wird zuteil	6	wurde zuteil	7	wurden zuteil	8	wurdest zuteil	10	wurde zuteil	12	werde zuteil	14	werdest zuteil	18	würde zuteil	19	würden zuteil	20	würdest zuteil	23	würden zuteil	25	zuteilwerden	28	zuteilwird	29	zuteilwerden	37	zuteilwerden	41	zuteilwerden	48	werd zuteil	51	zuteilzuwerden
zutreffen	participle_past	zugetroffen- like kassieren
zuwenden	6	wandte zu	7	wandten zu	8	wandtest zu	9	wandtet zu	10	wandte zu	11	wandten zu	18	wandte zu	19	wandten zu	20	wandtest zu	21	wandtet zu	22	wandte zu	23	wandten zu	30	zuwandte	31	zuwandten	32	zuwandtest	33	zuwandtet	34	zuwandte	35	zuwandten	42	zuwandte	43	zuwandten	44	zuwandtest	45	zuwandtet	46	zuwandte	47	zuwandten	53	zugewandt
zuwiderhandeln	participle_past	zuwidergehandelt- like kassieren	pl	handelt zuwider- like sein	sg	handle zuwider- like sein	verb_pres_1_pl	handeln zuwider- like machen	12	handele zuwider	14	handelest zuwider	15	handelet zuwider	20	handeltest zuwider	24	zuwiderhandle	25	zuwiderhandeln	29	zuwiderhandeln	37	zuwiderhandeln	41	zuwiderhandeln	51	zuwiderzuhandeln
zuwinken	53	zugewinkt
zwangseinweisen	participle_past	zwangseingewiesen- like kassieren	verb_pret	zwangseinwies- like schmeißen	verb_pret_3_sg	zwangseinwies- like schmeißen
überanstrengen	0	überanstrenge	1	überanstrengen	2	überanstrengst	3	überanstrengt	4	überanstrengt	5	überanstrengen	6	überanstrengte	7	überanstrengten	8	überanstrengtest	9	überanstrengtet	10	überanstrengte	11	überanstrengten	12	überanstrenge	13	überanstrengen	14	überanstrengest	15	überanstrenget	16	überanstrenge	17	überanstrengen	18	überanstrengte	19	überanstrengten	20	überanstrengtest	21	überanstrengtet	22	überanstrengte	23	überanstrengten	48	überanstreng	49	überanstrengt	53	überanstrengt
überbacken	53	überbacken
überbeanspruchen	0	überbeanspruche	1	überbeanspruchen	2	überbeanspruchst	3	überbeansprucht	4	überbeansprucht	5	überbeanspruchen	6	überbeanspruchte	7	überbeanspruchten	8	überbeanspruchtest	9	überbeanspruchtet	10	überbeanspruchte	11	überbeanspruchten	12	überbeanspruche	13	überbeanspruchen	14	überbeanspruchest	15	überbeanspruchet	16	überbeanspruche	17	überbeanspruchen	18	überbeanspruchte	19	überbeanspruchten	20	überbeanspruchtest	21	überbeanspruchtet	22	überbeanspruchte	23	überbeanspruchten	48	überbeanspruch	49	überbeansprucht	53	überbeansprucht
überessen	53	überessen
übergießen	53	übergossen
übermitteln	0	übermittle	1	übermitteln	2	übermittelst	3	übermittelt	4	übermittelt	5	übermitteln	6	übermittelte	7	übermittelten	8	übermitteltest	9	übermitteltet	10	übermittelte	11	übermittelten	12	übermittele	13	übermitteln	14	übermittelest	15	übermittelet	16	übermittele	17	übermitteln	18	übermittelte	19	übermittelten	20	übermitteltest	21	übermitteltet	22	übermittelte	23	übermittelten	48	übermittle	49	übermittelt	53	übermittelt
übernachten	0	übernachte	1	übernachten	2	übernachtest	3	übernachtet	4	übernachtet	5	übernachten	6	übernachtete	7	übernachteten	8	übernachtetest	9	übernachtetet	10	übernachtete	11	übernachteten	12	übernachte	13	übernachten	14	übernachtest	15	übernachtet	16	übernachte	17	übernachten	18	übernachtete	19	übernachteten	20	übernachtetest	21	übernachtetet	22	übernachtete	23	übernachteten	48	übernacht	49	übernachtet	53	übernachtet
überschreiben	51	zu überschreiben	53	überschrieben
überschreiten	8	überschrittest	9	überschrittet	32	überschrittest	33	überschrittet
übertünchen	51	zu übertünchen
übervorteilen	0	übervorteile	1	übervorteilen	2	übervorteilst	3	übervorteilt	4	übervorteilt	5	übervorteilen	6	übervorteilte	7	übervorteilten	8	übervorteiltest	9	übervorteiltet	10	übervorteilte	11	übervorteilten	12	übervorteile	13	übervorteilen	14	übervorteilest	15	übervorteilet	16	übervorteile	17	übervorteilen	18	übervorteilte	19	übervorteilten	20	übervorteiltest	21	übervorteiltet	22	übervorteilte	23	übervorteilten	48	übervorteil	49	übervorteilt	53	übervorteilt
"#,
    ),
};
