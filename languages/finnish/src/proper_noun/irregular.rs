//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`abl_sg`, `aallottarelta- like makedonia`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 518 stems, 1,236 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"aallotar	abl_sg	aallottarelta- like makedonia	ade_sg	aallottarella- like makedonia	all_sg	aallottare- like salokannel	ess_sg	aallottarena- like makedonia	gen_sg	aallottare- like salokannel	ill_sg	aallottareen- like ilmarinen	ine_sg	aallottaressa- like makedonia	par_pl	aallottar- like lahti	pl	aallottari- like lähi-itä	possessive_gen_sg	aallottare- like ilmarinen	tra_sg	aallottare- like salokannel
aaltio	83	aaltioihini
aarnio	83	aarnioihini
aikio	83	aikioihini
ailio	83	ailioihini
airio	83	airioihini
alankomaat	3	alankomaiden	11	alankomaihin
alavus	par_sg	alavutta- like ilmarinen
alkio	83	alkioihini
alpit	par_pl	alpp- like soini
ansio	83	ansioihini
antwerpen	2	antwerpenin
arppe	abl_sg	arpelta- like makedonia	ade_sg	arpella- like makedonia	all_sg	arpe- like salokannel	gen_sg	arpe- like salokannel	ine_sg	arpessa- like makedonia	pl	arpei- like lähi-itä	tra_sg	arpe- like salokannel
arvio	83	arvioihini
aunio	83	aunioihini
autio	83	autioihini
dubai	ill_sg	dubaihin- like ilmarinen
einiö	83	einiöihini
ensio	83	ensioihini
ensiö	83	ensiöihini
etyj	16	etyjlle
eufrosyne	4	eufrosynea	6	eufrosynessa	52	eufrosyneaan	62	eufrosynessaan	70	eufrosynestamme	82	eufrosyneensa	90	eufrosynellamme	100	eufrosyneltamme	122	eufrosynenaan
groznyi	ill_sg	groznyihin- like ilmarinen
haapio	83	haapioihini
harkimo	5	harkimoita	83	harkimoihini
heiniö	83	heiniöihini
heliö	83	heliöihini
helkiö	83	helkiöihini
helle	abl_sg	helteeltä- like makedonia	ade_sg	helteellä- like makedonia	all_sg	heltee- like salokannel	ess_sg	helte- like hietaniemi	gen_sg	heltee- like salokannel	ill_sg	helteeseen- like ilmarinen	ine_sg	helteessä- like makedonia	par_pl	helte- like roine	pl	heltei- like lähi-itä	possessive_gen_sg	heltee- like ilmarinen	tra_sg	heltee- like salokannel
hieta	3	hietojen	5	hietoja	11	hietoihin	52	hietaansa	163	hietoineni	167	hietoineen
hiiri	par_sg	hiirtä- like ilmarinen
hirsi	abl_sg	hirreltä- like makedonia	ade_sg	hirrellä- like makedonia	all_sg	hirre- like salokannel	gen_sg	hirre- like salokannel	ine_sg	hirressä- like makedonia	tra_sg	hirre- like salokannel	18	hirtenä	32	hirtensä	37	hirtensä	42	hirtensä	118	hirtenäni	119	hirtenäsi	120	hirtenämme	121	hirtenänne
hki	abl_sg	hgiltä- like makedonia	ade_sg	hgillä- like makedonia	all_sg	hgi- like salokannel	gen_sg	hgi- like kainuu	ine_sg	hgissä- like makedonia	tra_sg	hgi- like salokannel
holappa	11	holapoihin
hosio	83	hosioihini
hyypiö	83	hyypiöihini
häggman	abl_sg	häggmanilta- like makedonia	ade_sg	häggmanilla- like makedonia	all_sg	häggmani- like salokannel	ess_sg	häggmanina- like makedonia	gen_sg	häggmani- like salokannel	ill_sg	häggmaniin- like ilmarinen	ine_sg	häggmanissa- like makedonia	par_pl	häggman- like soini	par_sg	häggmania- like ilmarinen	possessive_gen_sg	häggmani- like ilmarinen	tra_sg	häggmani- like salokannel
häikiö	83	häikiöihini
härkin	abl_sg	härkkimeltä- like makedonia	ade_sg	härkkimellä- like makedonia	all_sg	härkkime- like salokannel	ess_sg	härkkim- like hietaniemi	gen_sg	härkkime- like salokannel	ill_sg	härkkimeen- like ilmarinen	ine_sg	härkkimessä- like makedonia	par_pl	härkkim- like leivonmäki	pl	härkkimi- like lähi-itä	possessive_gen_sg	härkkime- like ilmarinen	tra_sg	härkkime- like salokannel
ilmatar	abl_sg	ilmattarelta- like makedonia	ade_sg	ilmattarella- like makedonia	all_sg	ilmattare- like salokannel	ess_sg	ilmattarena- like makedonia	gen_sg	ilmattare- like salokannel	ill_sg	ilmattareen- like ilmarinen	ine_sg	ilmattaressa- like makedonia	par_pl	ilmattar- like lahti	pl	ilmattari- like lähi-itä	possessive_gen_sg	ilmattare- like ilmarinen	tra_sg	ilmattare- like salokannel
ilpotar	abl_sg	ilpottarelta- like makedonia	ade_sg	ilpottarella- like makedonia	all_sg	ilpottare- like salokannel	ess_sg	ilpottarena- like makedonia	gen_sg	ilpottare- like salokannel	ill_sg	ilpottareen- like ilmarinen	ine_sg	ilpottaressa- like makedonia	par_pl	ilpottar- like lahti	pl	ilpottari- like lähi-itä	possessive_gen_sg	ilpottare- like ilmarinen	tra_sg	ilpottare- like salokannel
impiö	83	impiöihini
iso-britannia	2	ison-britannian	4	isoa-britanniaa	6	isossa-britanniassa	8	isosta-britanniasta	10	isoon-britanniaan	12	isolla-britannialla	14	isolta-britannialta	16	isolle-britannialle	18	isona-britanniana	20	isoksi-britanniaksi	22	isotta-britanniatta	32	iso-britanniansa	38	ison-britanniani	39	ison-britanniasi	40	ison-britanniamme	41	ison-britannianne	42	ison-britanniansa	48	isoa-britanniaani	49	isoa-britanniaasi	50	isoa-britanniaamme	51	isoa-britanniaanne	52	isoa-britanniaansa	58	isossa-britanniassani	59	isossa-britanniassasi	60	isossa-britanniassamme	61	isossa-britanniassanne	62	isossa-britanniassaan	68	isosta-britanniastani	69	isosta-britanniastasi	70	isosta-britanniastamme	71	isosta-britanniastanne	72	isosta-britanniastaan	78	isoon-britanniaani	79	isoon-britanniaasi	80	isoon-britanniaamme	81	isoon-britanniaanne	82	isoon-britanniaansa	88	isolla-britanniallani	89	isolla-britanniallasi	90	isolla-britanniallamme	91	isolla-britanniallanne	92	isolla-britanniallaan	98	isolta-britannialtani	99	isolta-britannialtasi	100	isolta-britannialtamme	101	isolta-britannialtanne	102	isolta-britannialtaan	108	isolle-britannialleni	109	isolle-britanniallesi	110	isolle-britanniallemme	111	isolle-britanniallenne	112	isolle-britannialleen	118	isona-britannianani	119	isona-britannianasi	120	isona-britannianamme	121	isona-britanniananne	122	isona-britannianaan	128	isoksi-britanniakseni	129	isoksi-britanniaksesi	130	isoksi-britanniaksemme	131	isoksi-britanniaksenne	132	isoksi-britanniakseen	138	isotta-britanniattani	139	isotta-britanniattasi	140	isotta-britanniattamme	141	isotta-britanniattanne	142	isotta-britanniattaan
jokio	83	jokioihini
jokipii	3	jokipiiden	4	jokipiitä	5	jokipiitä	10	jokipiihin	37	jokipiinsä	52	jokipiitään	82	jokipiihinsä
jokivarsi	abl_sg	jokivarrelta- like makedonia	ade_sg	jokivarrella- like makedonia	all_sg	jokivarre- like salokannel	gen_sg	jokivarre- like kainuu	ine_sg	jokivarressa- like makedonia	tra_sg	jokivarre- like salokannel
jousi	par_sg	jousta- like ilmarinen
joutsen	ill_sg	joutseneen- like ilmarinen	par_pl	joutsen- like lahti	par_sg	joutsenta- like ilmarinen
juka	3	jukien	5	jukia	11	jukiin	163	jukineni	167	jukineen
jyykeä	52	jyykeätään	53	jyykeätäni
järviö	83	järviöihini
kaario	83	kaarioihini
kailio	83	kailioihini
kaipio	83	kaipioihini
kalevanpoika	abl_sg	kalevanpojalta- like makedonia	ade_sg	kalevanpojalla- like makedonia	all_sg	kalevanpoja- like salokannel	gen_sg	kalevanpoja- like salokannel	ine_sg	kalevanpojassa- like makedonia	pl	kalevanpoji- like lähi-itä	tra_sg	kalevanpoja- like salokannel
kallio	83	kallioihini
kallivere	4	kallivereä	6	kalliveressä	52	kallivereään	62	kalliveressään	70	kalliverestämme	82	kallivereensä	90	kalliverellämme	100	kallivereltämme	122	kalliverenään
kalpio	83	kalpioihini
kaltio	83	kaltioihini
kangasala	abl_sg	kangasalta- like makedonia	ade_sg	kangasalla- like makedonia	all_sg	kangasa- like salokannel
kapernaum	ess_sg	kapernaumina- like makedonia	gen_sg	kapernaumi- like kainuu	ill_sg	kapernaumiin- like ilmarinen	ine_sg	kapernaumissa- like makedonia	par_pl	kapernaum- like soini	par_sg	kapernaumia- like ilmarinen	possessive_gen_sg	kapernaumi- like ilmarinen
kastehelmi	4	kastehelmeä	6	kastehelmessä	52	kastehelmeään	62	kastehelmessään	70	kastehelmestämme	82	kastehelmeensä	90	kastehelmellämme	100	kastehelmeltämme	122	kastehelmenään
kaulio	83	kaulioihini
keltainenjoki	abl_sg	keltaiseltajoelta- like makedonia	ade_sg	keltaisellajoella- like makedonia	all_sg	keltaisellejoe- like salokannel	ess_sg	keltaisenajokena- like makedonia	gen_sg	keltaisestajoe- like altai	ill_sg	keltaiseenjokeen- like ilmarinen	ine_sg	keltaisessajoessa- like makedonia	par_sg	keltaistajokea- like ilmarinen	possessive_gen_sg	keltaisenjoke- like ilmarinen	tra_sg	keltaiseksijoe- like salokannel	2	keltaisenjoen	22	keltaisettajoetta	32	keltainenjokensa	138	keltaisettajoettani	139	keltaisettajoettasi	140	keltaisettajoettamme	141	keltaisettajoettanne	142	keltaisettajoettaan
keltainenmeri	abl_sg	keltaiseltamereltä- like makedonia	ade_sg	keltaisellamerellä- like makedonia	all_sg	keltaisellemere- like salokannel	ess_sg	keltaisenamer- like hietaniemi	gen_sg	keltaisestamere- like hietaniemi	ill_sg	keltaiseenmereen- like hietaniemi	ine_sg	keltaisessameressä- like makedonia	par_sg	keltaistamerta- like ilmarinen	possessive_gen_sg	keltaisenmere- like hietaniemi	tra_sg	keltaiseksimere- like salokannel	2	keltaisenmeren	22	keltaisettamerettä	138	keltaisettamerettäni	139	keltaisettamerettäsi	140	keltaisettamerettämme	141	keltaisettamerettänne	142	keltaisettamerettään
kentucky	4	kentuckya	6	kentuckyssa	52	kentuckyaan	62	kentuckyssaan	70	kentuckystamme	82	kentuckyynsa	90	kentuckyllamme	100	kentuckyltamme	122	kentuckynaan
kilpi	abl_sg	kilveltä- like makedonia	ade_sg	kilvellä- like makedonia	all_sg	kilve- like salokannel	gen_sg	kilve- like salokannel	ine_sg	kilvessä- like makedonia	pl	kilvi- like lähi-itä	tra_sg	kilve- like salokannel	18	kilpenä	19	kilpinä	32	kilpensä	37	kilpensä	42	kilpensä	118	kilpenäni	119	kilpenäsi	120	kilpenämme	121	kilpenänne	123	kilpinäni	124	kilpinäsi	125	kilpinämme	126	kilpinänne	127	kilpinään
kilpiö	83	kilpiöihini
kirkkovaltio	83	kirkkovaltioihini
kitee	ill_sg	kiteeseen- like ilmarinen
kontio	83	kontioihini
korkein	2	korkeimman	6	korkeimmassa	10	korkeimpaan	16	korkeimmalle	18	korkeimpana	20	korkeimmaksi	28	korkeimpani	62	korkeimmassaan	70	korkeimmastamme	82	korkeimpaansa	90	korkeimmallamme	100	korkeimmaltamme	108	korkeimmalleni	109	korkeimmallesi	110	korkeimmallemme	111	korkeimmallenne	112	korkeimmalleen	122	korkeimpanaan	128	korkeimmakseni	129	korkeimmaksesi	130	korkeimmaksemme	131	korkeimmaksenne	132	korkeimmakseen
korsnäs	2	korsnäsin
korte	ill_sg	kortteeseen- like ilmarinen	par_pl	kortte- like roine	par_sg	kortetta- like ilmarinen
kortet	abl_sg	kortteelta- like makedonia	ade_sg	kortteella- like makedonia	all_sg	korttee- like salokannel	ess_sg	kortteena- like makedonia	gen_sg	korttee- like salokannel	ill_sg	kortteeseen- like ilmarinen	ine_sg	kortteessa- like makedonia	par_pl	kortte- like roine	pl	korttei- like lähi-itä	possessive_gen_sg	korttee- like ilmarinen	tra_sg	korttee- like salokannel
kostet	abl_sg	kosteelta- like makedonia	ade_sg	kosteella- like makedonia	all_sg	kostee- like salokannel	ess_sg	kosteena- like makedonia	gen_sg	kostee- like salokannel	ill_sg	kosteeseen- like ilmarinen	ine_sg	kosteessa- like makedonia	par_pl	koste- like roine	possessive_gen_sg	kostee- like ilmarinen	tra_sg	kostee- like salokannel
kouki	par_pl	kouk- like soini	pl	kouei- like lähi-itä
kreus	abl_sg	kreulta- like makedonia	ade_sg	kreulla- like makedonia	all_sg	kreu- like salokannel	ess_sg	kreuna- like makedonia	gen_sg	kreu- like salokannel	ill_sg	kreuhun- like ilmarinen	ine_sg	kreussa- like makedonia	par_pl	kreu- like tapio	par_sg	kreuta- like ilmarinen	possessive_gen_sg	kreu- like ilmarinen	tra_sg	kreu- like salokannel	5	kreuita	53	kreuitani	57	kreuitaan	83	kreuihini
kulmaviivoitin	abl_sg	kulmaviivoittimelta- like makedonia	ade_sg	kulmaviivoittimella- like makedonia	all_sg	kulmaviivoittime- like salokannel	ess_sg	kulmaviivoittimena- like makedonia	gen_sg	kulmaviivoittime- like kainuu	ill_sg	kulmaviivoittimeen- like ilmarinen	ine_sg	kulmaviivoittimessa- like makedonia	par_pl	kulmaviivoittim- like ilmarinen	possessive_gen_sg	kulmaviivoittime- like ilmarinen	tra_sg	kulmaviivoittime- like salokannel
kuollutmeri	2	kuolleenmeren	4	kuolluttamerta	6	kuolleessameressä	10	kuolleeseenmereen	16	kuolleellemerelle	20	kuolleeksimereksi	28	kuolleenimereni	29	kuolleesimeresi	30	kuolleemmemeremme	31	kuolleennemerenne	32	kuolleensamerensä	48	kuolluttanimertani	49	kuolluttasimertasi	50	kuolluttammemertamme	51	kuolluttannemertanne	52	kuolluttaanmertaan	58	kuolleessanimeressäni	59	kuolleessasimeressäsi	60	kuolleessammemeressämme	61	kuolleessannemeressänne	62	kuolleessaanmeressään	68	kuolleestanimerestäni	69	kuolleestasimerestäsi	70	kuolleestammemerestämme	71	kuolleestannemerestänne	72	kuolleestaanmerestään	78	kuolleeseenimereeni	79	kuolleeseesimereesi	80	kuolleeseemmemereemme	81	kuolleeseennemereenne	82	kuolleeseensamereensä	88	kuolleellanimerelläni	89	kuolleellasimerelläsi	90	kuolleellammemerellämme	91	kuolleellannemerellänne	92	kuolleellaanmerellään	98	kuolleeltanimereltäni	99	kuolleeltasimereltäsi	100	kuolleeltammemereltämme	101	kuolleeltannemereltänne	102	kuolleeltaanmereltään	108	kuolleellenimerelleni	109	kuolleellesimerellesi	110	kuolleellemmemerellemme	111	kuolleellennemerellenne	112	kuolleelleenmerelleen	118	kuolleenanimerenäni	119	kuolleenasimerenäsi	120	kuolleenammemerenämme	121	kuolleenannemerenänne	122	kuolleenaanmerenään	128	kuolleeksenimerekseni	129	kuolleeksesimereksesi	130	kuolleeksemmemereksemme	131	kuolleeksennemereksenne	132	kuolleekseenmerekseen	138	kuolleettanimerettäni	139	kuolleettasimerettäsi	140	kuolleettammemerettämme	141	kuolleettannemerettänne	142	kuolleettaanmerettään
kuopio	83	kuopioihini
kurki	abl_sg	kurjelta- like makedonia	ade_sg	kurjella- like makedonia	all_sg	kurje- like salokannel	gen_sg	kurje- like salokannel	ine_sg	kurjessa- like makedonia	pl	kurji- like lähi-itä	tra_sg	kurje- like salokannel
kurttio	83	kurttioihini
kustaa	83	kustaaseeni
kuusi	par_sg	kuusta- like ilmarinen
kuusio	83	kuusioihini
kytö	82	kytöönsä
kärki	abl_sg	kärjeltä- like makedonia	ade_sg	kärjellä- like makedonia	all_sg	kärje- like salokannel	gen_sg	kärje- like salokannel	ine_sg	kärjessä- like makedonia	pl	kärji- like lähi-itä	tra_sg	kärje- like salokannel	18	kärkenä	19	kärkinä	32	kärkensä	37	kärkensä	42	kärkensä	118	kärkenäni	119	kärkenäsi	120	kärkenämme	121	kärkenänne	123	kärkinäni	124	kärkinäsi	125	kärkinämme	126	kärkinänne	127	kärkinään
käsivarsi	abl_sg	käsivarrelta- like makedonia	ade_sg	käsivarrella- like makedonia	all_sg	käsivarre- like salokannel	gen_sg	käsivarre- like kainuu	ine_sg	käsivarressa- like makedonia	tra_sg	käsivarre- like salokannel
kääpä	abl_sg	käävältä- like makedonia	ade_sg	käävällä- like makedonia	all_sg	käävä- like salokannel	gen_sg	käävä- like salokannel	ine_sg	käävässä- like makedonia	pl	käävi- like lähi-itä	tra_sg	käävä- like salokannel	19	kääpinä	123	kääpinäni	124	kääpinäsi	125	kääpinämme	126	kääpinänne	127	kääpinään
laapio	83	laapioihini
lainio	83	lainioihini
laitio	83	laitioihini
lampio	83	lampioihini
lehtiö	83	lehtiöihini
leiniö	83	leiniöihini
leskio	83	leskioihini
liechtenstein	4	liechtensteinia	6	liechtensteinissa	52	liechtensteiniaan	62	liechtensteinissaan	70	liechtensteinistamme	82	liechtensteiniinsa	90	liechtensteinillamme	100	liechtensteiniltamme	122	liechtensteininaan
linnunrata	par_sg	linnunrataa- like makedonia
lohi	par_sg	lohta- like ilmarinen
loijas	abl_sg	loikkaalta- like makedonia	ade_sg	loikkaalla- like makedonia	all_sg	loikkaa- like salokannel	ess_sg	loikkaana- like makedonia	gen_sg	loikkaa- like salokannel	ill_sg	loikkaaseen- like ilmarinen	ine_sg	loikkaassa- like makedonia	par_pl	loikka- like roine	pl	loikkai- like lähi-itä	possessive_gen_sg	loikkaa- like ilmarinen	tra_sg	loikkaa- like salokannel
lovetar	abl_sg	lovettarelta- like makedonia	ade_sg	lovettarella- like makedonia	all_sg	lovettare- like salokannel	ess_sg	lovettarena- like makedonia	gen_sg	lovettare- like kainuu	ill_sg	lovettareen- like ilmarinen	ine_sg	lovettaressa- like makedonia	par_pl	lovettar- like ilmarinen	possessive_gen_sg	lovettare- like ilmarinen	tra_sg	lovettare- like salokannel
lumio	83	lumioihini
lumme	abl_sg	lumpeelta- like makedonia	ade_sg	lumpeella- like makedonia	all_sg	lumpee- like salokannel	ess_sg	lumpeena- like makedonia	gen_sg	lumpee- like salokannel	ill_sg	lumpeeseen- like ilmarinen	ine_sg	lumpeessa- like makedonia	par_pl	lumpe- like roine	pl	lumpei- like lähi-itä	possessive_gen_sg	lumpee- like ilmarinen	tra_sg	lumpee- like salokannel
lumparland	ess_sg	lumparlandina- like makedonia	gen_sg	lumparlandi- like kainuu	ill_sg	lumparlandiin- like ilmarinen	ine_sg	lumparlandissa- like makedonia	par_pl	lumparland- like soini	par_sg	lumparlandia- like ilmarinen	possessive_gen_sg	lumparlandi- like ilmarinen
luoteisterritoriot	par_pl	luoteisterritorio- like tapio	83	luoteisterritorioihini
mainio	83	mainioihini
meriö	83	meriöihini
moisio	83	moisioihini
molukit	par_pl	molukk- like soini
muotio	83	muotioihini
mustameri	abl_sg	mustaltamereltä- like makedonia	ade_sg	mustallamerellä- like makedonia	all_sg	mustallemere- like salokannel	ess_sg	mustanamer- like hietaniemi	gen_sg	mustastamere- like hietaniemi	ill_sg	mustaanmereen- like hietaniemi	ine_sg	mustassameressä- like makedonia	par_sg	mustaamerta- like ilmarinen	possessive_gen_sg	mustanmere- like hietaniemi	tra_sg	mustaksimere- like salokannel	2	mustanmeren	22	mustattamerettä	32	mustamerensä	138	mustattamerettäni	139	mustattamerettäsi	140	mustattamerettämme	141	mustattamerettänne	142	mustattamerettään
máni	4	mánia	6	mánissa	52	mániaan	62	mánissaan	70	mánistamme	82	mániinsa	90	mánillamme	100	mániltamme	122	máninaan
mäkiö	83	mäkiöihini
mänty	abl_sg	männyltä- like makedonia	ade_sg	männyllä- like makedonia	all_sg	männy- like salokannel	gen_sg	männy- like salokannel	ine_sg	männyssä- like makedonia	pl	männyi- like lähi-itä	tra_sg	männy- like salokannel
neitsyt	abl_sg	neitsyeltä- like makedonia	ade_sg	neitsyellä- like makedonia	all_sg	neitsye- like salokannel	ess_sg	neitsy- like hietaniemi	gen_sg	neitsye- like kainuu	ill_sg	neitsyeen- like ilmarinen	ine_sg	neitsyessä- like makedonia	par_pl	neitsy- like ilmarinen	possessive_gen_sg	neitsye- like ilmarinen	tra_sg	neitsye- like salokannel
nepal	ess_sg	nepalina- like makedonia	gen_sg	nepali- like kainuu	ill_sg	nepaliin- like ilmarinen	ine_sg	nepalissa- like makedonia	par_pl	nepal- like soini	par_sg	nepalia- like ilmarinen	possessive_gen_sg	nepali- like ilmarinen
niili	4	niilia	6	niilissa	52	niiliaan	62	niilissaan	70	niilistamme	82	niiliinsa	90	niilillamme	100	niililtamme	122	niilinaan
niittyvuopio	83	niittyvuopioihini
nikupeteri	4	nikupeteriä	5	nikupetereitä	6	nikupeterissä	7	nikupetereissä	47	nikupeteriensä	52	nikupeteriään	62	nikupeterissään	70	nikupeteristämme	82	nikupeteriinsä	87	nikupetereihinsä	90	nikupeterillämme	100	nikupeteriltämme	122	nikupeterinään
nuotio	83	nuotioihini
nurmio	83	nurmioihini
oivio	83	oivioihini
paasio	83	paasioihini
palander	abl_sg	palanderilta- like makedonia	ade_sg	palanderilla- like makedonia	all_sg	palanderi- like salokannel	ess_sg	palanderina- like makedonia	gen_sg	palanderi- like salokannel	ill_sg	palanderiin- like ilmarinen	ine_sg	palanderissa- like makedonia	par_pl	palander- like soini	par_sg	palanderia- like ilmarinen	possessive_gen_sg	palanderi- like ilmarinen	tra_sg	palanderi- like salokannel
pantsar	abl_sg	pantsarilta- like makedonia	ade_sg	pantsarilla- like makedonia	all_sg	pantsari- like salokannel	ess_sg	pantsarina- like makedonia	gen_sg	pantsari- like salokannel	ill_sg	pantsariin- like ilmarinen	ine_sg	pantsarissa- like makedonia	par_pl	pantsar- like soini	par_sg	pantsaria- like ilmarinen	possessive_gen_sg	pantsari- like ilmarinen	tra_sg	pantsari- like salokannel
papua-uusi-guinea	2	papua-uuden-guinean	4	papua-uutta-guineaa	6	papua-uudessa-guineassa	8	papua-uudesta-guineasta	10	papua-uuteen-guineaan	12	papua-uudella-guinealla	14	papua-uudelta-guinealta	16	papua-uudelle-guinealle	18	papua-uutena-guineana	20	papua-uudeksi-guineaksi	22	papua-uudetta-guineatta	28	papua-uuteni-guineani	29	papua-uutesi-guineasi	30	papua-uutemme-guineamme	31	papua-uutenne-guineanne	32	papua-uutensa-guineansa	38	papua-uuteni-guineani	39	papua-uutesi-guineasi	40	papua-uutemme-guineamme	41	papua-uutenne-guineanne	42	papua-uutensa-guineansa	48	papua-uuttani-guineaani	49	papua-uuttasi-guineaasi	50	papua-uuttamme-guineaamme	51	papua-uuttanne-guineaanne	52	papua-uuttaan-guineaansa	58	papua-uudessani-guineassani	59	papua-uudessasi-guineassasi	60	papua-uudessamme-guineassamme	61	papua-uudessanne-guineassanne	62	papua-uudessaan-guineassaan	68	papua-uudestani-guineastani	69	papua-uudestasi-guineastasi	70	papua-uudestamme-guineastamme	71	papua-uudestanne-guineastanne	72	papua-uudestaan-guineastaan	78	papua-uuteeni-guineaani	79	papua-uuteesi-guineaasi	80	papua-uuteemme-guineaamme	81	papua-uuteenne-guineaanne	82	papua-uuteensa-guineaansa	88	papua-uudellani-guineallani	89	papua-uudellasi-guineallasi	90	papua-uudellamme-guineallamme	91	papua-uudellanne-guineallanne	92	papua-uudellaan-guineallaan	98	papua-uudeltani-guinealtani	99	papua-uudeltasi-guinealtasi	100	papua-uudeltamme-guinealtamme	101	papua-uudeltanne-guinealtanne	102	papua-uudeltaan-guinealtaan	108	papua-uudelleni-guinealleni	109	papua-uudellesi-guineallesi	110	papua-uudellemme-guineallemme	111	papua-uudellenne-guineallenne	112	papua-uudelleen-guinealleen	118	papua-uutenani-guineanani	119	papua-uutenasi-guineanasi	120	papua-uutenamme-guineanamme	121	papua-uutenanne-guineananne	122	papua-uutenaan-guineanaan	128	papua-uudekseni-guineakseni	129	papua-uudeksesi-guineaksesi	130	papua-uudeksemme-guineaksemme	131	papua-uudeksenne-guineaksenne	132	papua-uudekseen-guineakseen	138	papua-uudettani-guineattani	139	papua-uudettasi-guineattasi	140	papua-uudettamme-guineattamme	141	papua-uudettanne-guineattanne	142	papua-uudettaan-guineattaan
partio	83	partioihini
paul	abl_sg	paulilta- like makedonia	ade_sg	paulilla- like makedonia	all_sg	pauli- like salokannel	ess_sg	paulina- like makedonia	gen_sg	pauli- like salokannel	ill_sg	pauliin- like ilmarinen	ine_sg	paulissa- like makedonia	par_pl	paul- like soini	par_sg	paulia- like ilmarinen	possessive_gen_sg	pauli- like ilmarinen	tra_sg	pauli- like salokannel
pentateukki	abl_sg	pentateuiilta- like makedonia	ade_sg	pentateuiilla- like makedonia	all_sg	pentateuii- like salokannel	gen_sg	pentateuii- like kainuu	ine_sg	pentateuiissa- like makedonia	tra_sg	pentateuii- like salokannel	18	pentateukkina	32	pentateukkinsa	42	pentateukkinsa	118	pentateukkinani	119	pentateukkinasi	120	pentateukkinamme	121	pentateukkinanne
perkiö	83	perkiöihini
perkkiö	83	perkkiöihini
perth	2	perthin
pjongjang	ess_sg	pjongjangina- like makedonia	gen_sg	pjongjangi- like kainuu	ill_sg	pjongjangiin- like ilmarinen	ine_sg	pjongjangissa- like makedonia	par_pl	pjongjang- like soini	par_sg	pjongjangia- like ilmarinen	possessive_gen_sg	pjongjangi- like ilmarinen
pohjoismaat	3	pohjoismaiden	11	pohjoismaihin
posio	83	posioihini
punainenmeri	abl_sg	punaiseltamereltä- like makedonia	ade_sg	punaisellamerellä- like makedonia	all_sg	punaisellemere- like salokannel	ess_sg	punaisenamer- like hietaniemi	gen_sg	punaisestamere- like hietaniemi	ill_sg	punaiseenmereen- like hietaniemi	ine_sg	punaisessameressä- like makedonia	par_sg	punaistamerta- like ilmarinen	possessive_gen_sg	punaisenmere- like hietaniemi	tra_sg	punaiseksimere- like salokannel	2	punaisenmeren	22	punaisettamerettä	138	punaisettamerettäni	139	punaisettamerettäsi	140	punaisettamerettämme	141	punaisettamerettänne	142	punaisettamerettään
punkalaidun	abl_sg	punkalaitumelta- like makedonia	ade_sg	punkalaitumella- like makedonia	all_sg	punkalaitume- like salokannel	ess_sg	punkalaitumena- like makedonia	gen_sg	punkalaitume- like kainuu	ill_sg	punkalaitumeen- like ilmarinen	ine_sg	punkalaitumessa- like makedonia	par_pl	punkalaitum- like ilmarinen	possessive_gen_sg	punkalaitume- like ilmarinen	tra_sg	punkalaitume- like salokannel
puutio	83	puutioihini
pyreneet	3	pyreneiden	5	pyreneitä	11	pyreneihin
päiviö	83	päiviöihini
pöntiö	83	pöntiöihini
pöykiö	83	pöykiöihini
pöyliö	83	pöyliöihini
pöytä	par_sg	pöytää- like makedonia
rae	ill_sg	rakeeseen- like ilmarinen	par_pl	rake- like roine	par_sg	raetta- like ilmarinen
rainio	83	rainioihini
raisio	83	raisioihini
raiskio	83	raiskioihini
raitio	83	raitioihini
raitis	abl_sg	raittiilta- like makedonia	ade_sg	raittiilla- like makedonia	all_sg	raittii- like salokannel	ess_sg	raittiina- like makedonia	gen_sg	raittii- like salokannel	ill_sg	raittiiseen- like ilmarinen	ine_sg	raittiissa- like makedonia	par_pl	raitti- like roine	pl	raittii- like lähi-itä	possessive_gen_sg	raittii- like ilmarinen	tra_sg	raittii- like salokannel
raivio	83	raivioihini
rantio	83	rantioihini
raunio	83	raunioihini
rautio	83	rautioihini
rein	4	reinia	6	reinissa	52	reiniaan	62	reinissaan	70	reinistamme	82	reiniinsa	90	reinillamme	100	reiniltamme	122	reininaan
renja	5	renjia	7	renjissa	47	renjiensa	87	renjiinsa
riipi	abl_sg	riiviltä- like makedonia	ade_sg	riivillä- like makedonia	all_sg	riivi- like salokannel	gen_sg	riivi- like salokannel	ine_sg	riivissä- like makedonia	pl	riivei- like lähi-itä	tra_sg	riivi- like salokannel
rovio	83	rovioihini
ruutu	82	ruutuunsä
ryöppy	abl_sg	ryöpyltä- like makedonia	ade_sg	ryöpyllä- like makedonia	all_sg	ryöpy- like salokannel	gen_sg	ryöpy- like salokannel	ine_sg	ryöpyssä- like makedonia	pl	ryöpyi- like lähi-itä	tra_sg	ryöpy- like salokannel	18	ryöppynä	19	ryöppyinä	32	ryöppynsä	37	ryöppynsä	42	ryöppynsä	118	ryöppynäni	119	ryöppynäsi	120	ryöppynämme	121	ryöppynänne	123	ryöppyinäni	124	ryöppyinäsi	125	ryöppyinämme	126	ryöppyinänne	127	ryöppyinään
rönty	abl_sg	rönnyltä- like makedonia	ade_sg	rönnyllä- like makedonia	all_sg	rönny- like salokannel	gen_sg	rönny- like salokannel	ine_sg	rönnyssä- like makedonia	pl	rönnyi- like lähi-itä	tra_sg	rönny- like salokannel
röytiö	83	röytiöihini
saario	83	saarioihini
saarnio	83	saarnioihini
sainio	83	sainioihini
sairio	83	sairioihini
salmio	83	salmioihini
samoa	52	samoataan	53	samoatani
sario	83	sarioihini
savio	83	savioihini
sengoku-kausi	52	sengoku-kauttaan
simontaival	3	simontaipalien	5	simontaipalia	6	simontaipalessa	10	simontaipaleeseen	16	simontaipalelle	20	simontaipaleksi	28	simontaipaleni	33	simontaipaleeni	34	simontaipaleesi	35	simontaipaleemme	36	simontaipaleenne	62	simontaipalessaan	70	simontaipalestamme	82	simontaipaleeseensa	90	simontaipalellamme	100	simontaipaleltamme	108	simontaipalelleni	109	simontaipalellesi	110	simontaipalellemme	111	simontaipalellenne	112	simontaipalelleen	122	simontaipalenaan	128	simontaipalekseni	129	simontaipaleksesi	130	simontaipaleksemme	131	simontaipaleksenne	132	simontaipalekseen	167	simontaipalineen
sirniö	83	sirniöihini
siuko	1	siuvot	6	siuvossa	16	siuvolle	17	siuvoille	18	siukona	19	siukoina	20	siuvoksi	32	siukonsa	37	siukonsa	42	siukonsa	62	siuvossaan	70	siuvostamme	90	siuvollamme	100	siuvoltamme	108	siuvolleni	109	siuvollesi	110	siuvollemme	111	siuvollenne	112	siuvolleen	118	siukonani	119	siukonasi	120	siukonamme	121	siukonanne	123	siukoinani	124	siukoinasi	125	siukoinamme	126	siukoinanne	127	siukoinaan	128	siuvokseni	129	siuvoksesi	130	siuvoksemme	131	siuvoksenne	132	siuvokseen
soinio	83	soinioihini
soivio	83	soivioihini
sudeettialueet	par_pl	sudeettialue- like roine
sukunimetön	abl_sg	sukunimettömältä- like makedonia	ade_sg	sukunimettömällä- like makedonia	all_sg	sukunimettömä- like salokannel	ess_sg	sukunimettömänä- like makedonia	gen_sg	sukunimettömä- like salokannel	ill_sg	sukunimettömään- like ilmarinen	ine_sg	sukunimettömässä- like makedonia	par_pl	sukunimettöm- like härmä	pl	sukunimettömi- like lähi-itä	possessive_gen_sg	sukunimettömä- like ilmarinen	tra_sg	sukunimettömä- like salokannel
suntio	83	suntioihini
suonio	83	suonioihini
susi	par_sg	sutta- like ilmarinen
susijengi	4	susijengiä	6	susijengissä	52	susijengiään	62	susijengissään	70	susijengistämme	82	susijengiinsä	90	susijengillämme	100	susijengiltämme	122	susijenginään
suvitie	3	suviteiden	4	suvitietä	5	suviteitä	6	suvitiessä	11	suviteihin	52	suvitietään	62	suvitiessään	70	suvitiestämme	82	suvitiehensä	90	suvitiellämme	100	suvitieltämme	122	suvitienään	163	suviteineni	167	suviteineen
tainio	83	tainioihini
talonpoika	abl_sg	talonpojalta- like makedonia	ade_sg	talonpojalla- like makedonia	all_sg	talonpoja- like salokannel	gen_sg	talonpoja- like salokannel	ine_sg	talonpojassa- like makedonia	pl	talonpoji- like lähi-itä	tra_sg	talonpoja- like salokannel
talvio	83	talvioihini
talvitie	3	talviteiden	4	talvitietä	5	talviteitä	6	talvitiessä	11	talviteihin	52	talvitietään	62	talvitiessään	70	talvitiestämme	82	talvitiehensä	90	talvitiellämme	100	talvitieltämme	122	talvitienään	163	talviteineni	167	talviteineen
tampio	83	tampioihini
tapio	83	tapioihini
timperi	4	timperia	5	timpereita	6	timperissa	7	timpereissa	47	timperiensa	52	timperiaan	62	timperissaan	70	timperistamme	82	timperiinsa	87	timpereihinsa	90	timperillamme	100	timperiltamme	122	timperinaan
toivio	83	toivioihini
tre	4	tretta	6	treessa	52	trettaan	62	treessaan	70	treestamme	82	treeseensa	90	treellamme	100	treeltamme	122	treenaan
tshekki	4	tshekkia	5	tshekkeja	6	tshekissa	7	tshekeissa	47	tshekkiensa	52	tshekkiaan	62	tshekissaan	70	tshekistamme	82	tshekkiinsa	87	tshekkeihinsa	90	tshekillamme	100	tshekiltamme	122	tshekkinaan
tyynimeri	abl_sg	tyyneltämereltä- like makedonia	ade_sg	tyynellämerellä- like makedonia	all_sg	tyynellemere- like salokannel	ess_sg	tyynenämer- like hietaniemi	gen_sg	tyynestämere- like hietaniemi	ill_sg	tyyneenmereen- like ilmarinen	ine_sg	tyynessämeressä- like makedonia	par_sg	tyyntämerta- like ilmarinen	possessive_gen_sg	tyynenmere- like ilmarinen	tra_sg	tyyneksimere- like salokannel	2	tyynenmeren	22	tyynettämerettä	32	tyynimerensä	138	tyynettämerettäni	139	tyynettämerettäsi	140	tyynettämerettämme	141	tyynettämerettänne	142	tyynettämerettään
uusi-guinea	2	uuden-guinean	4	uutta-guineaa	6	uudessa-guineassa	8	uudesta-guineasta	10	uuteen-guineaan	12	uudella-guinealla	14	uudelta-guinealta	16	uudelle-guinealle	18	uutena-guineana	20	uudeksi-guineaksi	22	uudetta-guineatta	28	uuteni-guineani	29	uutesi-guineasi	30	uutemme-guineamme	31	uutenne-guineanne	32	uutensa-guineansa	38	uuteni-guineani	39	uutesi-guineasi	40	uutemme-guineamme	41	uutenne-guineanne	42	uutensa-guineansa	48	uuttani-guineaani	49	uuttasi-guineaasi	50	uuttamme-guineaamme	51	uuttanne-guineaanne	52	uuttaan-guineaansa	58	uudessani-guineassani	59	uudessasi-guineassasi	60	uudessamme-guineassamme	61	uudessanne-guineassanne	62	uudessaan-guineassaan	68	uudestani-guineastani	69	uudestasi-guineastasi	70	uudestamme-guineastamme	71	uudestanne-guineastanne	72	uudestaan-guineastaan	78	uuteeni-guineaani	79	uuteesi-guineaasi	80	uuteemme-guineaamme	81	uuteenne-guineaanne	82	uuteensa-guineaansa	88	uudellani-guineallani	89	uudellasi-guineallasi	90	uudellamme-guineallamme	91	uudellanne-guineallanne	92	uudellaan-guineallaan	98	uudeltani-guinealtani	99	uudeltasi-guinealtasi	100	uudeltamme-guinealtamme	101	uudeltanne-guinealtanne	102	uudeltaan-guinealtaan	108	uudelleni-guinealleni	109	uudellesi-guineallesi	110	uudellemme-guineallemme	111	uudellenne-guineallenne	112	uudelleen-guinealleen	118	uutenani-guineanani	119	uutenasi-guineanasi	120	uutenamme-guineanamme	121	uutenanne-guineananne	122	uutenaan-guineanaan	128	uudekseni-guineakseni	129	uudeksesi-guineaksesi	130	uudeksemme-guineaksemme	131	uudeksenne-guineaksenne	132	uudekseen-guineakseen	138	uudettani-guineattani	139	uudettasi-guineattasi	140	uudettamme-guineattamme	141	uudettanne-guineattanne	142	uudettaan-guineattaan
uusi-kaledonia	2	uuden-kaledonian	4	uutta-kaledoniaa	6	uudessa-kaledoniassa	8	uudesta-kaledoniasta	10	uuteen-kaledoniaan	12	uudella-kaledonialla	14	uudelta-kaledonialta	16	uudelle-kaledonialle	18	uutena-kaledoniana	20	uudeksi-kaledoniaksi	22	uudetta-kaledoniatta	32	uusi-kaledoniansa	38	uuden-kaledoniani	39	uuden-kaledoniasi	40	uuden-kaledoniamme	41	uuden-kaledonianne	42	uuden-kaledoniansa	48	uutta-kaledoniaani	49	uutta-kaledoniaasi	50	uutta-kaledoniaamme	51	uutta-kaledoniaanne	52	uutta-kaledoniaansa	58	uudessa-kaledoniassani	59	uudessa-kaledoniassasi	60	uudessa-kaledoniassamme	61	uudessa-kaledoniassanne	62	uudessa-kaledoniassaan	68	uudesta-kaledoniastani	69	uudesta-kaledoniastasi	70	uudesta-kaledoniastamme	71	uudesta-kaledoniastanne	72	uudesta-kaledoniastaan	78	uuteen-kaledoniaani	79	uuteen-kaledoniaasi	80	uuteen-kaledoniaamme	81	uuteen-kaledoniaanne	82	uuteen-kaledoniaansa	88	uudella-kaledoniallani	89	uudella-kaledoniallasi	90	uudella-kaledoniallamme	91	uudella-kaledoniallanne	92	uudella-kaledoniallaan	98	uudelta-kaledonialtani	99	uudelta-kaledonialtasi	100	uudelta-kaledonialtamme	101	uudelta-kaledonialtanne	102	uudelta-kaledonialtaan	108	uudelle-kaledonialleni	109	uudelle-kaledoniallesi	110	uudelle-kaledoniallemme	111	uudelle-kaledoniallenne	112	uudelle-kaledonialleen	118	uutena-kaledonianani	119	uutena-kaledonianasi	120	uutena-kaledonianamme	121	uutena-kaledoniananne	122	uutena-kaledonianaan	128	uudeksi-kaledoniakseni	129	uudeksi-kaledoniaksesi	130	uudeksi-kaledoniaksemme	131	uudeksi-kaledoniaksenne	132	uudeksi-kaledoniakseen	138	uudetta-kaledoniattani	139	uudetta-kaledoniattasi	140	uudetta-kaledoniattamme	141	uudetta-kaledoniattanne	142	uudetta-kaledoniattaan
uusi-seelanti	1	uudet-seelannit	2	uuden-seelannin	3	uusien-seelantien	4	uutta-seelantia	5	uusia-seelanteja	6	uudessa-seelannissa	7	uusissa-seelanneissa	8	uudesta-seelannista	9	uusista-seelanneista	10	uuteen-seelantiin	11	uusiin-seelanteihin	12	uudella-seelannilla	13	uusilla-seelanneilla	14	uudelta-seelannilta	15	uusilta-seelanneilta	16	uudelle-seelannille	17	uusille-seelanneille	18	uutena-seelantina	19	uusina-seelanteina	20	uudeksi-seelanniksi	21	uusiksi-seelanneiksi	22	uudetta-seelannitta	23	uusitta-seelanneitta	25	uusin-seelannein	32	uusi-seelantinsa	33	uudet-seelantini	34	uudet-seelantisi	35	uudet-seelantimme	36	uudet-seelantinne	37	uudet-seelantinsa	38	uuden-seelantini	39	uuden-seelantisi	40	uuden-seelantimme	41	uuden-seelantinne	42	uuden-seelantinsa	43	uusien-seelantieni	44	uusien-seelantiesi	45	uusien-seelantiemme	46	uusien-seelantienne	47	uusien-seelantiensa	48	uutta-seelantiani	49	uutta-seelantiasi	50	uutta-seelantiamme	51	uutta-seelantianne	52	uutta-seelantiaan	53	uusia-seelantejani	54	uusia-seelantejasi	55	uusia-seelantejamme	56	uusia-seelantejanne	57	uusia-seelantejaan	58	uudessa-seelannissani	59	uudessa-seelannissasi	60	uudessa-seelannissamme	61	uudessa-seelannissanne	62	uudessa-seelannissaan	63	uusissa-seelanneissani	64	uusissa-seelanneissasi	65	uusissa-seelanneissamme	66	uusissa-seelanneissanne	67	uusissa-seelanneissaan	68	uudesta-seelannistani	69	uudesta-seelannistasi	70	uudesta-seelannistamme	71	uudesta-seelannistanne	72	uudesta-seelannistaan	73	uusista-seelanneistani	74	uusista-seelanneistasi	75	uusista-seelanneistamme	76	uusista-seelanneistanne	77	uusista-seelanneistaan	78	uuteen-seelantiini	79	uuteen-seelantiisi	80	uuteen-seelantiimme	81	uuteen-seelantiinne	82	uuteen-seelantiinsa	83	uusiin-seelanteihini	84	uusiin-seelanteihisi	85	uusiin-seelanteihimme	86	uusiin-seelanteihinne	87	uusiin-seelanteihinsa	88	uudella-seelannillani	89	uudella-seelannillasi	90	uudella-seelannillamme	91	uudella-seelannillanne	92	uudella-seelannillaan	93	uusilla-seelanneillani	94	uusilla-seelanneillasi	95	uusilla-seelanneillamme	96	uusilla-seelanneillanne	97	uusilla-seelanneillaan	98	uudelta-seelanniltani	99	uudelta-seelanniltasi	100	uudelta-seelanniltamme	101	uudelta-seelanniltanne	102	uudelta-seelanniltaan	103	uusilta-seelanneiltani	104	uusilta-seelanneiltasi	105	uusilta-seelanneiltamme	106	uusilta-seelanneiltanne	107	uusilta-seelanneiltaan	108	uudelle-seelannilleni	109	uudelle-seelannillesi	110	uudelle-seelannillemme	111	uudelle-seelannillenne	112	uudelle-seelannilleen	113	uusille-seelanneilleni	114	uusille-seelanneillesi	115	uusille-seelanneillemme	116	uusille-seelanneillenne	117	uusille-seelanneilleen	118	uutena-seelantinani	119	uutena-seelantinasi	120	uutena-seelantinamme	121	uutena-seelantinanne	122	uutena-seelantinaan	123	uusina-seelanteinani	124	uusina-seelanteinasi	125	uusina-seelanteinamme	126	uusina-seelanteinanne	127	uusina-seelanteinaan	128	uudeksi-seelannikseni	129	uudeksi-seelanniksesi	130	uudeksi-seelanniksemme	131	uudeksi-seelanniksenne	132	uudeksi-seelannikseen	133	uusiksi-seelanneikseni	134	uusiksi-seelanneiksesi	135	uusiksi-seelanneiksemme	136	uusiksi-seelanneiksenne	137	uusiksi-seelanneikseen	138	uudetta-seelannittani	139	uudetta-seelannittasi	140	uudetta-seelannittamme	141	uudetta-seelannittanne	142	uudetta-seelannittaan	143	uusitta-seelanneittani	144	uusitta-seelanneittasi	145	uusitta-seelanneittamme	146	uusitta-seelanneittanne	147	uusitta-seelanneittaan	163	uusine-seelanteineni	164	uusine-seelanteinesi	165	uusine-seelanteinemme	166	uusine-seelanteinenne	167	uusine-seelanteineen
uusikaarlepyy	abl_sg	uudeltakaarlepyyltä- like makedonia	ade_sg	uudellakaarlepyyllä- like makedonia	all_sg	uudellekaarlepyy- like salokannel	ess_sg	uutenakaarlepyynä- like makedonia	gen_sg	uudestakaarlepyy- like hietaniemi	ill_sg	uuteenkaarlepyyhyn- like ilmarinen	ine_sg	uudessakaarlepyyssä- like makedonia	par_sg	uuttakaarlepyytä- like ilmarinen	possessive_gen_sg	uudenkaarlepyy- like ilmarinen	tra_sg	uudeksikaarlepyy- like salokannel	2	uudenkaarlepyyn	22	uudettakaarlepyyttä	32	uusikaarlepyynsä	138	uudettakaarlepyyttäni	139	uudettakaarlepyyttäsi	140	uudettakaarlepyyttämme	141	uudettakaarlepyyttänne	142	uudettakaarlepyyttään
uusikaupunki	abl_sg	uudeltakaupungilta- like makedonia	ade_sg	uudellakaupungilla- like makedonia	all_sg	uudellekaupungi- like salokannel	ess_sg	uutenakaupunkina- like makedonia	gen_sg	uudestakaupungi- like altai	ill_sg	uuteenkaupunkiin- like ilmarinen	ine_sg	uudessakaupungissa- like makedonia	par_sg	uuttakaupunkia- like ilmarinen	possessive_gen_sg	uudenkaupunki- like ilmarinen	tra_sg	uudeksikaupungi- like salokannel	2	uudenkaupungin	22	uudettakaupungitta	32	uusikaupunkinsa	138	uudettakaupungittani	139	uudettakaupungittasi	140	uudettakaupungittamme	141	uudettakaupungittanne	142	uudettakaupungittaan
uusikylä	abl_sg	uudeltakylältä- like makedonia	ade_sg	uudellakylällä- like makedonia	all_sg	uudellekylä- like salokannel	ess_sg	uutenakylänä- like makedonia	gen_sg	uudestakylä- like hietaniemi	ill_sg	uuteenkylään- like ilmarinen	ine_sg	uudessakylässä- like makedonia	par_sg	uuttakylää- like makedonia	possessive_gen_sg	uudenkylä- like ilmarinen	tra_sg	uudeksikylä- like salokannel	1	uusikylät	2	uudenkylän	7	uusikylissä	9	uusikylistä	11	uusikyliin	13	uusikylillä	15	uusikyliltä	17	uusikylille	19	uusikylinä	21	uusikyliksi	22	uudettakylättä	23	uusikylittä	25	uusikylin	32	uusikylänsä	37	uusikylänsä	63	uusikylissäni	64	uusikylissäsi	65	uusikylissämme	66	uusikylissänne	67	uusikylissään	73	uusikylistäni	74	uusikylistäsi	75	uusikylistämme	76	uusikylistänne	77	uusikylistään	83	uusikyliini	84	uusikyliisi	85	uusikyliimme	86	uusikyliinne	87	uusikyliinsä	93	uusikylilläni	94	uusikylilläsi	95	uusikylillämme	96	uusikylillänne	97	uusikylillään	103	uusikyliltäni	104	uusikyliltäsi	105	uusikyliltämme	106	uusikyliltänne	107	uusikyliltään	113	uusikylilleni	114	uusikylillesi	115	uusikylillemme	116	uusikylillenne	117	uusikylilleen	123	uusikylinäni	124	uusikylinäsi	125	uusikylinämme	126	uusikylinänne	127	uusikylinään	133	uusikylikseni	134	uusikyliksesi	135	uusikyliksemme	136	uusikyliksenne	137	uusikylikseen	138	uudettakylättäni	139	uudettakylättäsi	140	uudettakylättämme	141	uudettakylättänne	142	uudettakylättään	143	uusikylittäni	144	uusikylittäsi	145	uusikylittämme	146	uusikylittänne	147	uusikylittään	163	uusikylineni	164	uusikylinesi	165	uusikylinemme	166	uusikylinenne
uusimaa	abl_sg	uudeltamaalta- like makedonia	ade_sg	uudellamaalla- like makedonia	all_sg	uudellemaa- like salokannel	ess_sg	uutenamaana- like makedonia	gen_sg	uudestamaa- like altai	ill_sg	uuteenmaahan- like ilmarinen	ine_sg	uudessamaassa- like makedonia	par_sg	uuttamaata- like ilmarinen	possessive_gen_sg	uudenmaa- like ilmarinen	tra_sg	uudeksimaa- like salokannel	1	uusimaat	2	uudenmaan	7	uusimaissa	9	uusimaista	11	uusimaihin	13	uusimailla	15	uusimailta	17	uusimaille	19	uusimaina	21	uusimaiksi	22	uudettamaatta	23	uusimaitta	25	uusimain	32	uusimaansa	37	uusimaansa	63	uusimaissani	64	uusimaissasi	65	uusimaissamme	66	uusimaissanne	67	uusimaissaan	73	uusimaistani	74	uusimaistasi	75	uusimaistamme	76	uusimaistanne	77	uusimaistaan	83	uusimaihini	84	uusimaihisi	85	uusimaihimme	86	uusimaihinne	87	uusimaihinsa	93	uusimaillani	94	uusimaillasi	95	uusimaillamme	96	uusimaillanne	97	uusimaillaan	103	uusimailtani	104	uusimailtasi	105	uusimailtamme	106	uusimailtanne	107	uusimailtaan	113	uusimailleni	114	uusimaillesi	115	uusimaillemme	116	uusimaillenne	117	uusimailleen	123	uusimainani	124	uusimainasi	125	uusimainamme	126	uusimainanne	127	uusimainaan	133	uusimaikseni	134	uusimaiksesi	135	uusimaiksemme	136	uusimaiksenne	137	uusimaikseen	138	uudettamaattani	139	uudettamaattasi	140	uudettamaattamme	141	uudettamaattanne	142	uudettamaattaan	143	uusimaittani	144	uusimaittasi	145	uusimaittamme	146	uusimaittanne	147	uusimaittaan	163	uusimaineni	164	uusimainesi	165	uusimainemme	166	uusimainenne
vainio	83	vainioihini
valio	83	valioihini
valitusvirret	3	valitusvirsien	5	valitusvirsiä	11	valitusvirsiin	33	valitusvirteni	34	valitusvirtesi	35	valitusvirtemme	36	valitusvirtenne	37	valitusvirtensä	163	valitusvirsineni	167	valitusvirsineen
vanhakaupunki	2	vanhankaupungin	4	vanhaakaupunkia	6	vanhassakaupungissa	10	vanhaankaupunkiin	16	vanhallekaupungille	18	vanhanakaupunkina	20	vanhaksikaupungiksi	28	vanhanikaupunkini	29	vanhasikaupunkisi	30	vanhammekaupunkimme	31	vanhannekaupunkinne	32	vanhansakaupunkinsa	48	vanhaanikaupunkiani	49	vanhaasikaupunkiasi	50	vanhaammekaupunkiamme	51	vanhaannekaupunkianne	52	vanhaansakaupunkiaan	58	vanhassanikaupungissani	59	vanhassasikaupungissasi	60	vanhassammekaupungissamme	61	vanhassannekaupungissanne	62	vanhassaankaupungissaan	68	vanhastanikaupungistani	69	vanhastasikaupungistasi	70	vanhastammekaupungistamme	71	vanhastannekaupungistanne	72	vanhastaankaupungistaan	78	vanhaanikaupunkiini	79	vanhaasikaupunkiisi	80	vanhaammekaupunkiimme	81	vanhaannekaupunkiinne	82	vanhaansakaupunkiinsa	88	vanhallanikaupungillani	89	vanhallasikaupungillasi	90	vanhallammekaupungillamme	91	vanhallannekaupungillanne	92	vanhallaankaupungillaan	98	vanhaltanikaupungiltani	99	vanhaltasikaupungiltasi	100	vanhaltammekaupungiltamme	101	vanhaltannekaupungiltanne	102	vanhaltaankaupungiltaan	108	vanhallenikaupungilleni	109	vanhallesikaupungillesi	110	vanhallemmekaupungillemme	111	vanhallennekaupungillenne	112	vanhalleenkaupungilleen	118	vanhananikaupunkinani	119	vanhanasikaupunkinasi	120	vanhanammekaupunkinamme	121	vanhanannekaupunkinanne	122	vanhanaankaupunkinaan	128	vanhaksenikaupungikseni	129	vanhaksesikaupungiksesi	130	vanhaksemmekaupungiksemme	131	vanhaksennekaupungiksenne	132	vanhakseenkaupungikseen	138	vanhattanikaupungittani	139	vanhattasikaupungittasi	140	vanhattammekaupungittamme	141	vanhattannekaupungittanne	142	vanhattaankaupungittaan
varkaus	par_sg	varkautta- like ilmarinen
vartio	83	vartioihini
vihreät	3	vihreiden	5	vihreitä	11	vihreisiin	37	vihreänsä	163	vihreineni	167	vihreineen
vihti	ill_sg	vihtiin- like ilmarinen
viio	83	viioihini
viirret	abl_sg	viirteeltä- like makedonia	ade_sg	viirteellä- like makedonia	all_sg	viirtee- like salokannel	ess_sg	viirte- like hietaniemi	gen_sg	viirtee- like salokannel	ill_sg	viirteeseen- like ilmarinen	ine_sg	viirteessä- like makedonia	par_pl	viirte- like roine	pl	viirtei- like lähi-itä	possessive_gen_sg	viirtee- like ilmarinen	tra_sg	viirtee- like salokannel
virrat	3	virtain	5	virtoja	11	virtoihin	19	virtoina	27	virtoineen
voipio	83	voipioihini
vuohi	par_sg	vuohta- like ilmarinen
vuokkiniemi	4	vuokkiniemeä	6	vuokkiniemessä	52	vuokkiniemeään	62	vuokkiniemessään	70	vuokkiniemestämme	82	vuokkiniemeensä	90	vuokkiniemellämme	100	vuokkiniemeltämme	122	vuokkiniemenään
vuolle	abl_sg	vuolteelta- like makedonia	ade_sg	vuolteella- like makedonia	all_sg	vuoltee- like salokannel	ess_sg	vuolteena- like makedonia	gen_sg	vuoltee- like salokannel	ill_sg	vuolteeseen- like ilmarinen	ine_sg	vuolteessa- like makedonia	par_pl	vuolte- like roine	pl	vuoltei- like lähi-itä	possessive_gen_sg	vuoltee- like ilmarinen	tra_sg	vuoltee- like salokannel
vuollet	abl_sg	vuolteelta- like makedonia	ade_sg	vuolteella- like makedonia	all_sg	vuoltee- like salokannel	ess_sg	vuolteena- like makedonia	gen_sg	vuoltee- like salokannel	ill_sg	vuolteeseen- like ilmarinen	ine_sg	vuolteessa- like makedonia	par_pl	vuolte- like roine	pl	vuoltei- like lähi-itä	possessive_gen_sg	vuoltee- like ilmarinen	tra_sg	vuoltee- like salokannel
vuorio	83	vuorioihini
vähäkyrö	abl_sg	vähältäkyröltä- like makedonia	ade_sg	vähälläkyröllä- like makedonia	all_sg	vähällekyrö- like salokannel	ess_sg	vähänäkyrönä- like makedonia	gen_sg	vähästäkyrö- like hietaniemi	ill_sg	vähäänkyröön- like ilmarinen	ine_sg	vähässäkyrössä- like makedonia	par_sg	vähääkyröä- like ilmarinen	possessive_gen_sg	vähänkyrö- like ilmarinen	tra_sg	vähäksikyrö- like salokannel	2	vähänkyrön	22	vähättäkyröttä	32	vähäkyrönsä	138	vähättäkyröttäni	139	vähättäkyröttäsi	140	vähättäkyröttämme	141	vähättäkyröttänne	142	vähättäkyröttään
västanfjärd	2	västanfjärdin
warkaus	par_sg	warkautta- like ilmarinen
yhdysvallat	3	yhdysvaltain	5	yhdysvaltoja	11	yhdysvaltoihin	33	yhdysvaltani	34	yhdysvaltasi	35	yhdysvaltamme	36	yhdysvaltanne	37	yhdysvaltansa	163	yhdysvaltoineni	167	yhdysvaltoineen
yykeä	52	yykeätään	53	yykeätäni
äikää	ill_sg	äikääseen- like ilmarinen	par_pl	äikä- like roine
"#,
    ),
};
