//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`comparative`, `astūti- like iacitūrus`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 73 stems, 197 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"ales	24	ālitī
alipes	5	ālipeda	7	ālipedum	9	ālipedum
altinas	7	altīnātum	9	altīnātum
anguimanus	2	anguimanus	6	anguimanūs	8	anguimanūs	10	anguimanī	12	anguimanuī	14	anguimanuī	16	anguimanō	19	anguimanōs	20	anguimanum	21	anguimanās	24	anguimanū	28	anguimanō	30	anguimanus
astutus	comparative	astūti- like iacitūrus
benedicus	comparative	benedīcenti- like iacitūrus
benignus	comparative	benīgni- like iacitūrus
bonus	comparative	meli- like iacitūrus	37	optimus
caelebs	adjective	caelib- like hȳoīdēs
capenas	7	capēnātum	9	capēnātum
carcerarius	30	carcerārī
celer	2	celeris	4	celere	19	celerēs	37	celerrimus
citer	comparative	citeri- like iacitūrus	37	citimus
coelebs	adjective	coelib- like hȳoīdēs
coeles	adjective	coelit- like pinguis
coemendus	adjective	coëmend- like iacitūrus	lemma	coëmend- like iacitūrus
compos	19	compotēs
compressus	37	compressimus
concolor	adjective	concolōr- like hȳoīdēs	lemma	concolor- like dēmittēns
confertus	36	confertior
congrex	adjective	congreg- like hȳoīdēs
cornipes	5	cornipeda	7	cornipedum	9	cornipedum
cothurnatus	36	cothurnātius
culpabilis	36	culpabilius
defessus	comparative	defessi- like iacitūrus
deses	adjective	dēsid- like pinguis
deterior	comparative	dēter- like miser
deterrimus	comparative	dēteri- like iacitūrus
dicax	adjective	dĭcāc- like pinguis	lemma	dĭcāx- like dēmittēns
dissolubilis	36	dissolūbilius
dives	comparative	dīviti- like iacitūrus
elamentabilis	37	ēlāmentābilissumus
ens	24	ente
esaianus	adjective	ēsāïān- like iacitūrus	lemma	ēsāïān- like iacitūrus
esculentus	comparative	esculenti- like iacitūrus
exlex	adjective	exlēg- like pinguis
exos	adjective	exoss- like pinguis
exter	37	extrēmus
falsiparens	adjective	falsiparent- like pinguis	lemma	falsiparēns- like dēmittēns
favorabilis	36	favōrābilius
ferinus	37	ferinīssimus
fluxus	comparative	flūxi- like iacitūrus
humidus	comparative	humidi- like iacitūrus
iens	0	ïēns	3	euntēs	4	ïēns	5	euntia	7	euntium	18	euntem	24	eunte
immaturus	comparative	immātūr- like miser
imprudens	adjective	imprūdent- like pinguis
impubes	adjective	impūber- like hȳoīdēs
inclemens	comparative	inclementi- like iacitūrus
inferus	37	īnfimus
infrons	adjective	īnfrond- like pinguis
inimicus	comparative	inimici- like iacitūrus
inops	7	inopum	9	inopum
inprudens	adjective	inprūdent- like pinguis
insalubris	comparative	insalūber- like miser	36	insalūbrius
insumptuosus	comparative	insūmptuōsi- like iacitūrus
interior	37	intimus
interstes	adjective	interstit- like pinguis
intimus	comparative	interi- like iacitūrus
intumus	comparative	interi- like iacitūrus
isaianus	adjective	īsāïān- like iacitūrus	lemma	īsāïān- like iacitūrus
iuvenis	24	iuvene	36	iūnior
laxus	comparative	laxi- like iacitūrus
macropus	adjective	macropod- like pinguis
magnus	36	maior	37	maximus
maledicus	comparative	maledīcenti- like iacitūrus
malus	comparative	pe- like iacitūrus	36	peior
mas	adjective	mar- like pinguis	4	mare
maximus	comparative	mai- like iacitūrus
mediocris	37	medioximus
microlepis	adjective	microlepid- like pinguis
multus	comparative	plū- like miser	36	plūs
munitus	36	mūnitior
necessarius	comparative	necessari- like iacitūrus
neuter	6	neutrīus	8	neutrīus
octuplex	19	octuplicēs
omniparens	adjective	omniparent- like pinguis	lemma	omniparēns- like dēmittēns
omnipotens	comparative	omnipotēnti- like iacitūrus
oportunus	36	oportunior
orthodoxus	comparative	orthodoxi- like iacitūrus
parissumus	comparative	pari- like iacitūrus
particeps	24	participe
parvus	comparative	min- like iacitūrus	37	minimus
pauperus	0	pauper	2	paupera	32	paupera
perceler	2	perceleris	4	percelere
pernox	3	pernoctēs	5	pernoctia	7	pernoctium	18	pernoctem	24	pernocte
phoenix	adjective	phoenīc- like hȳoīdēs
planus	comparative	plani- like iacitūrus
plus	5	plūra	19	plūrēs
posterus	37	postrēmus
princeps	24	prīncipe
prior	37	prīmus
prolixus	comparative	prōlixi- like iacitūrus
pronubans	19	prōnubantēs
prosperus	comparative	prosper- like miser
prudens	comparative	prudenti- like iacitūrus
pubes	adjective	pūber- like hȳoīdēs
quispiam	1	quīpiam	2	quaepiam	3	quaepiam	4	quodpiam	5	quaepiam	6	cuiuspiam	7	quōrumpiam	8	cuiuspiam	9	quārumpiam	12	cuipiam	13	quibuspiam	14	cuipiam	15	quibuspiam	17	quibuspiam	18	quempiam	19	quōspiam	20	quampiam	24	quōpiam	25	quibuspiam	27	quibuspiam	29	quibuspiam
quotusquisque	1	quotīquīque	2	quotaquaeque	3	quotaequaeque	4	quotumquidque	5	quotaquaeque	6	quotīcuiusque	7	quotōrumquōrumque	8	quotaecuiusque	9	quotārumquārumque	12	quotōcuique	13	quotīsquibusque	14	quotaecuique	18	quotumquemque	19	quotōsquōsque	20	quotamquamque	21	quotāsquāsque	24	quotōquōque	26	quotāquāque
rhetoricus	36	rhētoricōteros
senex	8	senis	18	senem	24	sene
serius	comparative	sēri- like iacitūrus
sesquialter	6	sēsquialterīus	8	sēsquialterīus
sinister	37	sinistimus
solutus	comparative	soluti- like iacitūrus
spadix	5	spādīca	7	spādīcum	18	spādīca	19	spādīcas
sphaeroides	lemma	sphaeroīdēs- like dēmittēns	1	sphaeroīdēs	6	sphaeroīdis	9	sphaeroīdium	10	sphaeroīdis	12	sphaeroīdī	13	sphaeroīdibus	15	sphaeroīdibus	16	sphaeroīdī	17	sphaeroīdibus	18	sphaeroīdem	20	sphaeroīdem	25	sphaeroīdibus	27	sphaeroīdibus	29	sphaeroīdibus	31	sphaeroīdēs
sublimis	36	sublimior
superior	37	suprēmus
superus	37	suprēmus
supinus	comparative	supini- like iacitūrus
tantusdem	1	tantīdem	4	tantundem	6	tantīdem	7	tantōrundem	9	tantārundem	10	tantīdem	12	tantōdem	13	tantīsdem	15	tantīsdem	16	tantōdem	17	tantīsdem	25	tantīsdem	27	tantīsdem	29	tantīsdem	31	tantīdem
tectus	comparative	tecti- like iacitūrus
tenuior	0	tenuïor	3	tenuïōrēs	4	tenuïus	5	tenuïōra	7	tenuïōrum	24	tenuïōre	37	tenuissimus
tenuis	5	tenuïa	7	tenuïum	9	tenuïum	36	tenuïor
tenuissimus	comparative	tenuï- like iacitūrus
transgener	5	trānsgenera
uber	24	ūberī
ulter	comparative	ulteri- like iacitūrus	37	ultimus
uternam	2	utranam	3	utraenam	4	utrumnam	5	utranam	6	utrīusnam	7	utrōrumnam	8	utrīusnam	9	utrārumnam	12	utrīnam	14	utrīnam	20	utramnam	24	utrōnam
velox	37	vēlocissimus
versicolor	24	versicolōre
vetus	adjective	veter- like hȳoīdēs	comparative	vetusti- like iacitūrus
viarius	30	viārī
"#,
    ),
};
