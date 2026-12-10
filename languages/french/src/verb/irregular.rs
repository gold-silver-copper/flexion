//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`verb_`, `accroisse- like passer`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 107 stems, 195 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"accroître	verb_	accroisse- like passer	verb_past_1_sg	accr- like paitre	verb_pres_1_pl	accroiss- like passer	verb_pres_1_sg	accro- like connaître
aller	0	vais	2	vas	5	vont	18	irai	30	aille	35	aillent	42	va
assavoir	verb	assaur- like passer	verb_	assache- like passer	verb_past_1_sg	ass- like paitre	verb_pres_1_pl	assav- like passer	verb_pres_1_sg	assai- like établir	5	assavent	31	assachions	33	assachiez	42	assache	43	assachons	44	assachez	46	assachant
avoir	verb	aur- like passer	verb_	aie- like passer	verb_past_1_sg	e- like paitre	verb_pres_1_pl	av- like passer	verb_pres_1_sg	a- like passer	0	ai	5	ont	31	ayons	33	ayez	34	ait	42	aie	43	ayons	44	ayez	46	ayant
bruire	verb_	bruisse- like passer	verb_pres_1_pl	bruiss- like passer
bugger	6	buggais	10	buggait	11	buggaient	12	buggai	46	buggant
chauvir	verb_pres_1_sg	chauvi- like établir	5	chauvent	30	chauve	32	chauves	34	chauve
circoncire	47	circoncis
conclure	verb_past_1_sg	concl- like paitre
connoître	verb_	connoisse- like passer	verb_past_1_sg	conn- like paitre	verb_pres_1_pl	connoiss- like passer	verb_pres_1_sg	conn- like asseoir
convaincre	verb_	convainque- like passer	verb_past_1_sg	convainqu- like établir	verb_pres_1_pl	convainqu- like passer	47	convaincu
croitre	verb_past_1_sg	crû- like ouïr	verb_pres_1_sg	croî- like établir
croître	verb_	croisse- like passer	verb_past_1_sg	crû- like ouïr	verb_pres_1_pl	croiss- like passer	verb_pres_1_sg	croî- like établir
devoir	47	dû
dire	3	dites
débugger	6	débuggais	10	débuggait	11	débuggaient	12	débuggai	46	débuggant
découdre	verb_	découse- like passer	verb_past_1_sg	décous- like rendre	verb_pres_1_pl	décous- like passer
décroître	verb_	décroisse- like passer	verb_past_1_sg	décr- like paitre	verb_pres_1_pl	décroiss- like passer	verb_pres_1_sg	décro- like connaître
estre	1	sommes	2	es	3	estes	6	estois	10	estoit	11	estoient	12	fus	13	fumes	15	fustes	18	seroi	31	soyons	33	soyez	34	soit	35	soient	40	fust	42	sois	43	soyons	44	soyez	47	esté
exclure	verb_past_1_sg	excl- like paitre
faillir	18	faudrai
falloir	4	faut	22	faudra	28	faudrait
foutre	verb_pres_1_sg	fou- like établir
frire	verb_pres_1_pl	fri- like passer
gésir	verb_	gise- like passer	verb_pres_1_pl	gis- like passer	verb_pres_1_sg	gi- like établir	25	gîrions	27	gîriez	37	gisassions	40	gisât	41	gisassent	43	gisions	47	geu
havoir	verb	haur- like passer	verb_	haie- like passer	verb_past_1_sg	he- like paitre	verb_pres_1_pl	hav- like passer	verb_pres_1_sg	ha- like passer	0	hai	5	hont	31	hayons	33	hayez	34	hait	42	haie	43	hayons	44	hayez	46	hayant
issir	verb_pres_1_sg	is- like établir	5	issent	25	issions	34	isse	37	issît
messeoir	verb	messiér- like passer	verb_	messiée- like passer	verb_pres_1_pl	messey- like passer	verb_pres_1_sg	messied- like passer	46	messéant
mourir	verb_	meure- like passer	verb_pres_1_sg	meur- like établir	47	mort
mouvoir	47	mû
naitre	verb_past_1_sg	naqu- like établir	47	né
naître	verb_past_1_sg	naqu- like établir	47	né
nuire	47	nui
occire	47	occis
parnuire	47	parnui
pleuvoir	verb	pleuvr- like passer	verb_	pleuve- like passer	verb_past_1_sg	pl- like paitre	verb_pres_1_pl	pleuv- like passer	verb_pres_1_sg	pleu- like établir
pouvoir	2	peux	5	peuvent	18	pourrai	30	puisse	31	puissions	33	puissiez	35	puissent
prévaloir	verb_	prévale- like passer
prévoir	18	prévoirai
rapiécer	verb_	rapièce- like passer	verb_pres_1_sg	rapièce- like passer
reconnoître	verb_	reconnoisse- like passer	verb_past_1_sg	reconn- like paitre	verb_pres_1_pl	reconnoiss- like passer	verb_pres_1_sg	reconn- like asseoir
recoudre	verb_	recouse- like passer	verb_past_1_sg	recous- like rendre	verb_pres_1_pl	recous- like passer
recroître	verb_	recroisse- like passer	verb_past_1_sg	recrû- like ouïr	verb_pres_1_pl	recroiss- like passer	verb_pres_1_sg	recroî- like établir
redire	3	redites
remourir	verb_	remeure- like passer	verb_pres_1_sg	remeur- like établir	47	remort
renaitre	verb_past_1_sg	renaqu- like établir	47	rené
renaître	verb_past_1_sg	renaqu- like établir	47	rené
renvoyer	verb	renverr- like passer	0	renvoie	2	renvoies	4	renvoie	5	renvoient	30	renvoie	32	renvoies	34	renvoie
repleuvoir	verb	repleuvr- like passer	verb_	repleuve- like passer	verb_past_1_sg	repl- like paitre	verb_pres_1_pl	repleuv- like passer	verb_pres_1_sg	repleu- like établir
reêtre	0	resuis	1	resommes	2	rees	3	reêtes	6	reétais	7	reétions	10	reétait	11	reétaient	12	refus	18	reserai	30	resois	31	resoyons	33	resoyez	34	resoit	35	resoient	42	resois	43	resoyons	44	resoyez	46	reétant	47	reété
réavoir	verb	réaur- like passer	verb_	réaie- like passer	verb_past_1_sg	rée- like paitre	verb_pres_1_pl	réav- like passer	verb_pres_1_sg	réa- like passer	0	réai	5	réont	31	réayons	33	réayez	34	réait	42	réaie	43	réayons	44	réayez	46	réayant
résoudre	verb_past_1_sg	résol- like paitre
réünir	6	réünissois	10	réünissoit	11	réünissoient	18	réüniroi
savoir	verb	saur- like passer	verb_	sache- like passer	verb_past_1_sg	s- like paitre	verb_pres_1_pl	sav- like passer	verb_pres_1_sg	sai- like établir	5	savent	31	sachions	33	sachiez	42	sache	43	sachons	44	sachez	46	sachant
seoir	verb	siér- like passer	verb_	siée- like passer	verb_pres_1_pl	sey- like passer	verb_pres_1_sg	sied- like rendre	46	séant
soir	1	seyons	6	seyais	7	seyions	10	seyait	11	seyaient	18	siérai	35	siéent	42	sieds	46	séant	47	sis
suffire	verb_past_1_sg	suff- like établir
surseoir	0	sursois	2	sursois	4	sursoit	5	sursoient	18	surseoirai	30	sursoie	32	sursoies	34	sursoie
tagger	6	taggais	10	taggait	11	taggaient	12	taggai	46	taggant
taire	verb_pres_1_sg	tai- like établir
vaincre	verb_	vainque- like passer	verb_past_1_sg	vainqu- like établir	verb_pres_1_pl	vainqu- like passer	47	vaincu
échoir	46	échéant
être	1	sommes	2	es	3	êtes	6	étais	7	étions	10	était	11	étaient	12	fus	18	serai	31	soyons	33	soyez	34	soit	35	soient	42	sois	43	soyons	44	soyez	46	étant	47	été
"#,
    ),
};
