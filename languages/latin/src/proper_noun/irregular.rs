//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`gen_sg`, `acherunt- like hippō`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 46 stems, 148 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"acheruns	gen_sg	acherunt- like hippō
adam	1	ādae	3	ādārum	5	ādīs
adonis	10	adōni
alcibiades	10	alcibiadē
alcides	6	alcīdēm
ali	2	alis	6	alim
alpis	3	alpium
anacreon	10	anacreon
anchises	8	anchisā
anio	gen_sg	aniēn- like hippō
ansprand	10	ansprande
aphesas	gen_sg	aphesānt- like nephelēis
aprilis	8	aprīlī
archipelagus	6	archipelagus	10	archipelagus
arctos	1	arctoe	11	arctī
arruns	gen_sg	arrunt- like hippō
atho	6	athōna
athon	6	athōna
athos	gen_sg	athō- like alī
atlas	10	ātlā
atys	gen_sg	āty- like capys
bathys	6	bathym
beelzebul	gen_sg	beelzebūl- like alcō
belisarius	10	belisārie
bruchion	2	brūchīī	4	brūchīō
caius	1	cāī	5	cāīs
caphereus	gen_sg	caphēreī- like alī	6	caphērea
carthago	12	carthāgine
cephenes	7	cēphēnes
ceres	gen_sg	cerer- like hippō
ceyx	gen_sg	cēȳc- like hippō
chaos	6	chaos	10	chaos
charieis	gen_sg	charient- like nephelēis
charmides	2	charmidāī	8	charmidē
chios	10	chie
chium	2	chīī	3	chīōrum	4	chīō	5	chīīs
chius	10	chie
ciceromastix	gen_sg	ciceromastīg- like hippō
clides	gen_sg	clid- like alcō
clio	2	clīūs
cocles	gen_sg	coclit- like hippō
conopium	2	conōpīī	4	conōpīō
constans	gen_sg	cōnstant- like hippō
copais	0	cōpāïs	6	cōpāïdem
corybas	10	corybā
cos	2	cōī	4	cōō	6	cōum	10	cōe
cotys	6	cotȳn	10	coty
crassipes	gen_sg	crassiped- like hippō
darius	2	dārīī	4	dārīō
decembrius	10	decembrie
deois	gen_sg	dēōid- like hippō
deus	10	deus
diogenes	6	diogenēs
dium	2	diī	4	dīō	8	dīō	12	dīī
dolopes	7	dolopēm
eliezer	gen_sg	eliezēr- like hippō
esaias	0	ēsāïās	6	ēsāïān
fagutal	2	fāgūtālis	4	fāgūtālī
fata	5	fātābus
fides	2	fideī	4	fideī	8	fidē
goethius	10	goethie
guenedota	2	guenedote	8	guenedotā	12	guenedotae
hales	gen_sg	halēt- like hippō
hannibal	gen_sg	hannibāl- like hippō
hercules	10	herculē
hilarius	10	hilarie
hipponax	gen_sg	hippōnāct- like hippō
hordienko	2	hordienkae	4	hordienkae	6	hordienkam
hugo	gen_sg	hugon- like alcō
hymen	gen_sg	hȳmen- like hippō
idomeneus	6	īdomenēa
iehova	8	iehōvā
iesus	gen_sg	jēsū- like alī	6	jēsūm
io	2	īūs
iolaus	0	ïolāus	6	ïolāum
ios	10	ie
iphigenia	6	īphigenīan
iris	10	īri
isaias	0	īsāïās	6	īsāïān
iscariotes	10	īscariōta
iudas	6	jūdām
iupiter	gen_sg	jov- like hippō
iuppiter	gen_sg	iov- like alcō
lade	6	lādem
lar	gen_sg	lart- like alcō
levita	0	lēvītēs	6	lēvītēn
liutprand	10	liutprande
lupercal	2	lupercālis	4	lupercālī
malaspina	2	malaespīnae	4	malaespīnae	6	malamspīnam	8	malāspīnā
maria	5	marīīs
mases	gen_sg	māsēt- like nephelēis
metamorphoses	3	metamorphōseōn	5	metamorphōsesin	7	metamorphōseis
minois	gen_sg	minoid- like hippō	4	minoidi	10	minoide
nechos	2	nechō	8	nechōe	10	nechō
nemesis	6	nemesin
noreia	0	nōrēïa	6	nōrēïam
novembrius	10	novembrie
nox	gen_sg	noct- like hippō
octobrius	10	octōbrie
oedipus	gen_sg	oedipod- like nephelēis
oenus	gen_sg	oenūnt- like nephelēis
ohium	2	ohīī	4	ohīō
palaemon	6	palaemōna
peleus	gen_sg	pēle- like nephelēis
pericles	10	periclē
polycrates	10	polycrates
pompeius	10	pompei
portucale	gen_sg	portucal- like hippō	6	portucale
procopius	10	procopie
putiphar	gen_sg	pūtīphār- like hippō
quintilis	8	quīntīlī
racinius	10	racīnie
rages	0	rages	2	ragis	4	ragī	12	ragī
sancus	4	sancō
sardis	1	sardīs	3	sardium	7	sardīs
satnioeis	gen_sg	satnioent- like hippō
selleis	gen_sg	sellēent- like nephelēis
septembrius	10	septembrie
shakespearius	10	shakespeārie
simois	gen_sg	simoent- like hippō
socrates	10	sōcratē
soloe	3	solōrum	5	solīs
soracte	8	sōractī
stadieus	4	stadiī	6	stadieā
tacfarinas	gen_sg	tacfarīnāt- like hippō
tethys	gen_sg	tēthy- like capys
thybris	6	thybrim
tigris	6	tigridim
tiryns	gen_sg	tīrynth- like hippō
traens	gen_sg	traent- like nephelēis
ugo	gen_sg	ugon- like alcō
vedius	2	vēdīī	4	vēdīō
venus	gen_sg	vener- like hippō
vesperies	6	vesperiem	8	vesperie
zeus	gen_sg	di- like nephelēis	8	die
zorobabel	gen_sg	zorobabēl- like hippō
"#,
    ),
};
