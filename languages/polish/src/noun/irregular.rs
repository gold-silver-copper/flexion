//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`gen_sg`, `amfimakr- like obraz`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 102 stems, 833 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abuna	4	abunowi
adagio	13	adagio
adhezya	12	adhezyo
adiudykacya	5	adiudykacyaom	7	adiudykacyae	11	adiudykacyach
adresat	7	adresatów
aerosanie	3	aerosań
aga	1	agowie
agonista	3	agonistów
agresor	7	agresorów
alkalifil	3	alkafili
alonż	3	alożny
ambasador	7	ambasadorów
amerykaniec	7	amerykańców	12	amerykańcze
amfimacer	gen_sg	amfimakr- like obraz	7	amfimakry
ansa	1	anse	7	anse
antecesor	7	antecesorów
antypapież	7	antypapieżów
aprowizator	1	aprowizatorze
archanioł	gen_sg	archaniele- like hardcore	3	archanioły
asan	4	acanu
asesor	7	asesorów
atmosferyki	1	amtmosferyki	3	amtmosferyków	5	amtmosferykom	7	amtmosferyki
auriga	1	aurogiwie
baba-chłop	4	babie-chłopowi	12	babie-chłopie
baklava	7	baklav
balownik	7	balowników
bankrut	7	bankrutów
barbarzyniec	7	barbarzyńców
baronostwo	3	baronostwa	5	baronostwu	7	baronostwo	11	baronostwie
batko	4	batku	8	batkiem	12	batko
bawół	6	bawoła
bałt	7	bałtów
beksa-lala	1	beksy-lale	3	beks-lal	7	beksy-lale	13	beksy-lale
bezbek	7	bezbeków
bezdeń	gen_sg	bezdni- like przestrzeń
biczownik	7	biczowników
bidaczysko	7	bidaczysków
bidak	7	bidaków
biedaczysko	7	biedaczysków
biedak	7	biedaków
bimbrownik	7	bimbrowników
bit	2	bit
bniec	gen_sg	bieńc- like bykowiec
bociek	gen_sg	boćk- like robak	6	boćka
bojownik	7	bojowników
boruta	7	borutów
bożec	1	bożcy
brakorób	7	brakorobów
braniec	7	brańców
brataniec	7	bratańców
breakdance	gen_sg	breakdans- like obraz
brizol	2	brizoli
brosma	3	brosm
brązownik	7	brązowników
budowlaniec	7	budowlańców
budyń	2	budyniu
buntownik	7	buntowników
burczymucha	3	burczymuchów	7	burczymuchów
bóg	4	bogu	7	bogów	8	bogiem	12	boże
bękart	7	bękartów
błazen	gen_sg	błaźnie- like hardcore
cannolo	1	cannoli	3	cannoli	5	cannoli	7	cannoli
casanova	1	casanovie
cebularz	7	cebularzy
cenzor	7	cenzorów
chrzest	gen_sg	chrzt- like obraz	7	chrzty
chłopek-roztropek	6	chłopka-roztropka	7	chłopków-roztropków
chłopiec	4	chłopcu
chłoptyś	7	chłoptysiów
ciamcia	2	ciamciciamci	3	ciamciów	7	ciamciów
ciapcia	3	ciapciów	7	ciapciów
ciapeć	2	ciapeciu
ciepłownik	7	ciepłowników
ciura	1	ciurowie
ciućma	3	ciuciem
co	2	czego	4	czemu	8	czym	10	czym
cokolwiek	2	czegokolwiek	4	czemukolwiek	8	czymkolwiek	10	czymkolwiek
cokół	2	cokoła
cośkolwiek	2	czegośkolwiek	4	czemuśkolwiek	8	czymśkolwiek	10	czymśkolwiek
cud	gen_sg	cud- like preliminaria
cudak	7	cudaków
cykor	7	cykorów
czarnuch	7	czarnuchów
czarodziej	3	czarodziei	7	czarodziei
czary-mary	3	czarów-marów
czeczeniec	7	czeczeńców
czerecha	gen_sg	czerec- like braha	7	czerechy
cześć	gen_sg	czci- like sieć
czynownik	7	czynowników
czynszownik	7	czynszowników
czyściec	0	czyściec
cóż	2	czegóż	4	czemuż	8	czymże	10	czymże
dech	2	tchu	4	tchu	8	tchem	10	tchu	12	tchu
dekownik	7	dekowników
dewa	10	karatece
diabeł	4	diabłu	7	diabły
diugoń	3	dugioni
dj	1	dj-e	10	dj-u	12	dj-u
dobro	3	dóbr
doktór	1	doktorzy
dom	2	domu
domownik	7	domowników
dorosły	1	dorośli
dorszyk	3	dorszów
drag	6	draga
drop	12	dropie
drzwi	3	drzwi
dulcynea	1	dulcynee	7	dulcynee
dyplomatołek	7	dyplomatołków
dzidzia-piernik	1	dzidzie-piernik	2	dzidzi-piernik	3	dzidzi-piernik	4	dzidzi-piernik	5	dzidziom-piernik	7	dzidzie-piernik	8	dzidzią-piernik	9	dzidziami-piernik	10	dzidzi-piernik	11	dzidziach-piernik	12	dzidziu-piernik	13	dzidzie-piernik
dziecioruch	7	dziecioruchów
dzieciorób	7	dzieciorobów
dzieciuch	7	dzieciuchów
dziegieć	2	dziegciu
dziekan	7	dziekanów
dziewosłąb	6	dziewosłęba
dziumdzia	3	dziumdź
dżinn	7	dżinnów
eksmąż	gen_sg	eksmęż- like król
ekspens	gen_sg	ekspens- like preliminaria
endemit	6	endemitu
eunuch	7	eunuchów
europoseł	10	europośle	12	europośle
ezt	gen_sg	ezt- like hardcore
faksymile	3	faksymiliów
funk	6	funku
fąfel	1	fąfele
gagatek	7	gagatków
gamrat	7	gamratów
garncarnia	3	grancarni
gazownik	7	gazowników
gałąź	gen_sg	gałęzi- like przestrzeń	lemma	gałąź- like obraz
geologia	8	geologia
giezło	10	gieźle
gogo	4	gogu	8	gogiem	12	gogo
goniec	7	gońców
gołąb	gen_sg	gołębi- like kleszcz	6	gołębia
gościec	0	gościec
gość	7	gości	9	gośćmi
grudzień	gen_sg	grudni- like kleszcz
gwałtownik	7	gwałtowników
gwiazdor	7	gwiazdorów
gwóźdź	gen_sg	gwoździ- like gospodarz
gzło	3	giezł	10	gźle
głasnost	gen_sg	głasnosti- like sieć	7	głasnosti
hacel	7	hacelów
harcownik	7	harcowników
hipcio	gen_sg	hipci- like bykowiec
hrabia	8	hrabim
hucuł	1	huculi
hurtownik	7	hurtowników
imac	1	imaci	7	imaci	8	imakiem
innostraniec	7	innostrańców
interlingua	4	interlingwie	6	interlingwę	8	interlingwą	10	interlingwie	12	interlingwo
ja	1	my	3	nas	4	mnie	5	nam	6	mnie	7	nas	8	mną	10	mnie
jajco	8	jajcem
japoniec	7	japońców
jarząb	6	jarzęba
jasiek	2	jaśka	6	jasiek
jastrząb	gen_sg	jastrzębi- like kleszcz	6	jastrzębia
jaśniepan	4	jaśniepanu	10	jaśniepanu
jeden	gen_sg	jedn- like radny	6	jednego	7	jednych	12	jeden
jedno	gen_sg	jedn- like radny	12	jedno
jedwab	2	jedwabiu
jeniec	7	jeńców
jeździec	1	jeźdźcy	12	jeźdźcze
junkier	1	junkrowie
jurodiwyj	gen_sg	jurodiw- like radny	6	jurodiwego	7	jurodiwych	12	jurodiwyj
juror	7	jurorów
kalander	7	kalandrów
kameduła	1	kameduli
kamrat	7	kamratów
kandydat	7	kandydatów
kapeć	6	kapcia
karaś	7	karasie
karo	12	karze
katol	1	katola
katownik	7	katowników
kierownik	7	kierowników
kieł	6	kieł
kiełzno	10	kiełźnie
kizia	3	kiź
kić	4	kiciu	6	kić
kiściec	0	kiściec
klecha	3	klechów	7	klechów
kniaź	3	kniaziów	7	kniaziów
kocioł	gen_sg	kotł- like lis
koczownik	7	koczowników
kojo	3	koi
kolej	2	kolei	3	kolei	4	kolei	10	kolei	12	kolei
komandor	7	komandorów
komuch	7	komuchów
koniuch	7	koniuchów
konkuter	2	konkutra
konkwistador	7	konkwistadorów
kontratenor	7	kontratenorów
kontredans	6	kontredansa
kontrkandydat	7	kontrkandydatów
kopciuch	7	kopciuchów
kopidół	1	kopidołowie
korzec	2	korcu
kosaciec	0	kosaciec
kot	4	kotu
kozioł	1	kozły	3	kozłów	4	kozłowi	5	kozłom	6	kozła	7	kozły	8	kozłem	10	koźle	12	koźle
kościec	0	kościec
kościół	gen_sg	kościele- like hardcore
kość	9	kośćmi
krosno	10	krośnie
króciec	0	króciec
kręciek	4	kręćkowi	6	kręćka	8	kręćkiem	10	kręćku	12	kręćku
ksiądz	gen_sg	księż- like preliminaria	3	księży	4	księdzu	7	księży	9	księżmi	12	księże
kto	4	komu	6	kogo	8	kim	10	kim
ktokolwiek	4	komukolwiek	6	kogokolwiek	8	kimkolwiek	10	kimkolwiek
ktoś	4	komuś	6	kogoś	8	kimś	10	kimś
któż	4	komuż	6	kogoż	8	kimże	10	kimże
kupido	4	kupidowi	6	kupida	12	kupidzie
kupno-sprzedaż	3	kupien-sprzedaży
kwakier	1	kwakrzy
kwiecień	gen_sg	kwietni- like kleszcz
kłusownik	7	kłusowników
lakiernik	7	lakiernicy
las	gen_sg	lesie- like hardcore
lato	10	lecie
led	2	led-a	10	led-zie	12	led-zie
lekkoduch	7	lekkoduchów
leniuch	7	leniuchów
lew	4	lwu	6	lwa
leworęki	7	leworękich
leżuch	7	leżuchów
liść	9	liśćmi
loża	3	lóż
major	7	majorów
margrabia	4	margarbiemu
matador	7	matadorów
matcha	3	matchy	5	matchy	7	matchę	9	matchą	13	matcho
matołek	7	matołków
matula	12	matulu
mech	2	mchu
melepeta	7	melepety
meszt	7	meszty
miedziownik	7	miedziowników
mirra	4	mirze	10	mirze
misie-patysie	1	misie-patysie	3	misiów-patysiów	7	misie-patysie	13	misie-patysie
monobrew	gen_sg	monobrwi- like dudy
monopolowy	7	monopolowych
morga	3	mórg
mosiek	1	mośkowie
mowa-trawa	7	mów-traw
mrówkolew	4	mrówkolwu	6	mrówkolwa
mufti	1	muftiowie
mularz	7	mularzy
mućka	3	muciek
mułła	4	mulle	10	mulle
my	3	nas	5	nam	7	nas
mysz	gen_sg	mysz- like dudy	3	myszy
myśl	gen_sg	myśl- like dudy	3	myśli
mól	gen_sg	mol- like kleszcz
mąż	gen_sg	męż- like król
mędrzec	12	mędrcze
męka	3	mąk
mężczyzna	1	mężczyźni
mężuś	3	mężusi	7	mężusi
młodożeniec	7	młodożeńców
młodzieniec	7	młodzieńców
narwaniec	7	narwańców
nibyliść	9	nibyliśćmi
nic	2	niczego	4	niczemu	8	niczym	10	niczym
niedbaluch	7	niedbaluchów
niejeden	gen_sg	niejedn- like radny	6	niejednego	7	niejednych	12	niejeden
nieprzyjaciel	3	nieprzyjaciół	7	nieprzyjaciół
nierób	7	nierobów
nieuk	1	neuki
nikiel	gen_sg	nikl- like obraz
ninja	1	ninjowie	3	ninjów	7	ninjów
nić	9	nićmi
nowożeniec	7	nowożeńców
nożownik	7	nożowników
nurogęś	9	nurogęśmi
nów	3	nowiów
nóż	gen_sg	noż- like kleszcz
obec	2	obcy	3	obcy	4	obcy	8	obcą	10	obcy	12	obcy
oberwaniec	7	oberwańców
oblubieniec	7	oblubieńców
obmównik	7	obmówników
obrzezaniec	7	obrzezańców
obłąkaniec	7	obłąkańców
obżarciuch	7	obżarciuchów
obżartuch	7	obżartuchów
ocel	7	ocelów
ociec	gen_sg	oćc- like król	0	ociec
odmieniec	7	odmieńców
odpowiednik	7	odpowiedniki
odszczepieniec	7	odszczepieńców
ogieniek	6	ogieniek	8	ogieńkiem
ojciec	gen_sg	ojc- like patron	4	ojcu	6	ojca	7	ojców	10	ojcu
ojczysko	6	ojczyska
oko	gen_sg	ocz- like dudy	3	oczu
okowy	3	oków
on	gen_sg	j- like radny	6	jego	8	nim	10	nim
ona	gen_sg	j- like stara	6	ją	8	nią	10	niej
oni	3	ich	5	im	7	ich
ono	gen_sg	j- like radny	6	je	8	nim	10	nim
ony	3	ich	5	im	7	ni
orzeł	4	orłu
oset	gen_sg	ost- like obraz
osiec	6	ośca
osieł	4	osłu	10	ośle	12	ośle
osioł	gen_sg	osł- like lis	4	osłu	6	osła
oszukaniec	7	oszukańców
oszust	1	oszuści
otręby	3	otrąb
owca	3	owiec
owies	2	owsa	6	owies
ozdrowieniec	7	ozdrowieńców
oćma	3	ociem
pan	4	panu
paparazzo	1	paparazzi	3	paparazzich	5	paparazzim	7	paparazzich
papież	7	papieżów
papla	7	paple
parób	7	parobów
pastuch	7	pastuchów
patyś	6	patyś
pawąz	2	pawęza
paćka	3	paciek
paź	gen_sg	pazi- like król	7	paziów
paździerzec	gen_sg	pazdzierc- like bykowiec
pc	gen_sg	pc-et- like lis
pesel	1	pesel-e	3	pesel-i	7	pesel-e	10	pesel-u	12	pesel-u
pgr	10	pgr-ze	12	pgr-ze
piecuch	7	piecuchów
pieniek	6	pieniek	8	pieńkiem
pieniądz	3	pieniędzy	9	pieniędzmi
pierdoły	3	pierdół
pierdziel	7	pierdzieli
pies	4	psu
piesiec	6	pieśca
pieszczoszek	7	pieszczoszków
pieśń	gen_sg	pieśni- like dudy
pigularz	7	pigularzy
pikolo	3	pikoli
pit	gen_sg	picie- like hardcore	4	pit-u
piąty	12	trzeci
pięknoduch	7	pięknoduchów
plecień	gen_sg	pletni- like kleszcz
pleciuch	7	pleciuchów
plociuch	7	plociuchów
podludzie	9	podludźmi
podpułkownik	7	podpułkowników
podryg	8	podrygiem
podskarbi	1	podskarbiowie
podwoj	3	podwoi
pogoniec	7	pogońców
pohaniec	7	pohańców
pojebaniec	7	pojebańców
polje	3	polji
pomazaniec	7	pomazańców
pontifex	gen_sg	pontifeks- like patron	6	pontifeksa
popapraniec	7	popaprańców
popijała	7	popijały
popiół	gen_sg	popiele- like hardcore
poroh	2	porohu
poseł	10	pośle	12	pośle
posraniec	7	posrańców
posłaniec	7	posłańców
powieść-rzeka	12	powieść-rzeko
powstaniec	7	powstańców
połownik	7	połowników
pracownik	7	pracowników
praojciec	gen_sg	praojc- like patron	4	praojcu	6	praojca	7	praojców	10	praojcu
praprzodek	7	praprzodków
prawnik	7	prawników
prawnuczek	7	prawnuczków
praworęki	7	praworękich
prequel	2	prequela
prezes	7	prezesów
procent	1	procent	2	procent	3	procent	7	procent
prodziekan	7	prodziekanów
profesor	7	profesorów
profesorostwo	3	profesorostwa	5	profesorostwu	7	profesorostwa
prowizor	7	prowizorów
przebieraniec	7	przebierańców
przechodzień	1	przechodnie	3	przechodniów	6	przechodnia	7	przechodniów
przeciwnik	7	przeciwników
przeddzień	gen_sg	przededni- like kleszcz
przedwieć	1	przedwieciowie
przeor	7	przeorów
przodek	7	przodków
przyjaciel	3	przyjaciół	5	przyjaciołom	7	przyjaciół	9	przyjaciółmi
przypisaniec	7	przypisańców
przysłowie	3	przysłów
psor	7	psorów
pustogłów	gen_sg	pustogłow- like patron
pułkownik	7	pułkowników
półbóg	4	półbogu	7	półbogów	8	półbogiem
półjedwab	2	półjedwabiu
półsen	gen_sg	półśnie- like hardcore
pędziwiatr	gen_sg	pędziwietrze- like hardcore
płeć	gen_sg	płci- like przestrzeń
płótno	3	płócien
quale	gen_sg	quali- like preliminaria
ratownik	7	ratowników
raz	3	razy
rebe	1	rebowie	3	rebów	4	rebemu	6	rebego	7	rebów	10	rebem
rekrut	7	rekrutów
rewizor	7	rewizorów
reż	gen_sg	rż- like moc
roczek	gen_sg	latk- like preliminaria	3	latek
rodak	7	rodaków
rok	1	lata	3	lat	5	latom	7	lata
romeo	10	romeo
rozczochraniec	7	rozczochrańców
rozmownik	7	rozmowników
rozmównik	7	rozmówników
roztrzepaniec	7	roztrzepańców
rybałt	7	rybałtów
rysownik	7	rysowników
rytownik	7	rytowników
rzecz	gen_sg	rzecz- like dudy	3	rzeczy
rzeczpospolita	gen_sg	rzeczypospolit- like stara	5	rzeczompospolitym	7	rzeczypospolite	8	rzecząpospolitą	9	rzeczamipospolitymi	11	rzeczachpospolitych
rzezaniec	7	rzezańców
rzępoła	1	rzępole	13	rzępoły
rówień	gen_sg	równi- like przestrzeń
rąsia	3	rąś
ręka	1	ręce	3	rąk	7	ręce
samobój	7	samobójów	12	samobój
samozwaniec	7	samozwańców
sanie	3	sań
sebix	gen_sg	sebiksie- like hardcore	1	sebiksi
sen	gen_sg	śnie- like hardcore
sequel	2	sequela
sio	2	siego	3	sich	4	siemu	5	sim	7	sio	8	sim	10	sim	12	sio
siostrzeniec	7	siostrzeńców
siwuch	7	siwuchów
skafander	7	skafandrów
skalpel	3	skalpeli
skazaniec	7	skazańców
skrzypce	3	skrzypiec
skubaniec	7	skubańców
skupień	3	skupniów	7	skupniów
skurkowaniec	7	skurkowańców
smoluch	7	smoluchów
soból	gen_sg	sobol- like kleszcz
solidaruch	7	solidaruchów
sor	10	sor-ze	12	sor-ze
sponsor	7	sponsorów
sprawnik	7	sprawników
sprzedaj	2	sprzedai	3	sprzedai	4	sprzedai	10	sprzedai	12	sprzedai
sprzymierzeniec	7	sprzymierzeńców
spłacheć	3	spłachciów
starolas	gen_sg	starolesie- like hardcore
starosta	1	starostowie
staruch	7	staruchów
starzec	12	starcze
statua	gen_sg	statu- like dudy	3	statui
stołownik	7	stołowników
straceniec	7	straceńców
strzygoń	3	strzygoniów
styczeń	3	styczniów
stópkarz	7	stópkarze
sukcesor	7	sukcesorów
sukinkot	4	sukinkotu
suv	2	suv-a
swąd	gen_sg	swędzie- like hardcore	2	swędu	4	swędowi	8	swędem
szabla	3	szabel
szabrownik	7	szabrowników
szankier	7	szankrów
szansa	1	szanse	7	szanse
szczypce	3	szczypiec
szewc	10	szewcu
szkieł	1	szieły
szmalcownik	7	szmalcowników
szmondak	7	szmondaków
szmugiel	gen_sg	szmugl- like obraz
sól	gen_sg	sol- like moc	7	sole
sąsiad	gen_sg	sąsiedzie- like hardcore	1	sąsiedzi
sąsiada	4	sąsiedzie	10	sąsiedzie
słoweniec	7	słoweńców
słowo	3	słów
sługa	3	sług	7	sług
słój	2	słoja
tamandua	gen_sg	tamandu- like dudy	3	tamandui
tamburmajor	7	tamburmajorów
tarczownik	7	tarczowników
tata	1	tatowie
tato	4	tacie	6	tatę	8	tatą
telepracownik	7	telepracowników
temat-rzeka	7	tematy-rzekach
tenor	7	tenorów
toreador	7	toreadorów
torreador	7	torreadorów
tracz	3	traczy	7	traczy
trajluś	6	trajluś
trampek	3	trampek
trance	gen_sg	trans- like obraz
trele-morele	1	trele-morele	7	trele-morele	13	trele-morele
trusia	7	trusie
trzebieniec	7	trzebieńców
trzewa	3	trzewi
turek	1	turcy
tułów	gen_sg	tułowi- like gospodarz
twardziel	7	twardzieli
ty	4	tobie	6	ciebie	8	tobą	10	tobie
tydzień	gen_sg	tygodni- like kleszcz
tysiąc	3	tysięcy
tytoń	2	tytoniu
ubogi	1	ubodzy
ucho	gen_sg	usz- like dudy	3	uszu
uciecha	gen_sg	uciec- like braha	7	uciechy
uczeniec	7	uczeńców
uczeń	1	uczniowie
ulaniec	7	ulańców
ulubieniec	7	ulubieńców
uparciuch	7	uparciuchów
update	10	updacie	12	updacie
uprząż	gen_sg	uprzęż- like moc	lemma	uprząż- like obraz
urwipołeć	3	urwipołciów	6	urwipołcia	7	urwipołciów
utrapieniec	7	utrapieńców
uzbek	7	uzbeków
uzdrowieniec	7	uzdrowieńców
użytkownik	7	użytkowników
vat	gen_sg	vacie- like hardcore	4	vat-u
wartownik	7	wartowników
warzywnik	7	warzywników
waćpan	10	waćpanu
wesz	2	wszy	3	wszy	4	wszy	8	wszą	10	wszy	12	wszy
wiatr	gen_sg	wietrze- like hardcore
wicehrabia	3	wicehrabich	10	wicehrabi
wiceminister	1	wiceminstrowie
wiceprezes	7	wiceprezesów
wici	3	wici
wierzeje	3	wierzei
wieś	gen_sg	wsi- like przestrzeń	7	wsie
więzień	gen_sg	więźni- like król	lemma	więź- like uczeń	7	więźniów
wnuczek	7	wnuczków
woj	6	woj	7	wojowie
wojownik	7	wojowników
wolnomularz	7	wolnomularzy
wrota	3	wrót
wróg	8	wrogiem
współadresat	7	współadresatów
współplemieniec	7	współplemieńców
współwięzień	gen_sg	współwięźni- like król	lemma	współwięź- like uczeń	7	współwięźniów
wstręciuch	7	wstręciuchów
wsza	3	wesz
wszyscy	3	wszystkich	5	wszystkim	7	wszystkich
wszystko	2	wszystkiego	4	wszystkiemu	8	wszystkim	10	wszystkim
wy	3	was	5	wam	7	was
wybraniec	7	wybrańców
wygnaniec	7	wygnańców
wykidajło	4	wykidajle	6	wykidajłę	8	wykidajłą
wykolejeniec	7	wykolejeńców
wykształciuch	7	wykształciuchów
wół	6	wołu
wąż	gen_sg	węż- like gospodarz
wędrownik	7	wędrowników
węgier	1	węgrzy
węgieł	6	węgieł
włosień	lemma	włoś- like uczeń
włók	2	włóka
xbox	6	xboksa
xiądz	gen_sg	xięż- like preliminaria	3	xięży	4	xiędzu	7	xięży	9	xiężmi	12	xięże
zacofaniec	7	zacofańców
zając	3	zajęcy
zakrystian	3	zakrystian	7	zakrystian
zakrój	3	zakroi
zaprzaniec	7	zaprzańców
zaprzedaniec	7	zaprzedańców
zarośla	3	zarośli
zawadiaka	7	zawadiaki	13	zawadiaki
zbójnicki	6	zbójnickiego
zesłaniec	7	zesłańców
ziele	gen_sg	zioł- like preliminaria	3	ziół
ziemia	3	ziem
ziemiokrąg	2	ziemiokręga
zięć	1	zięciowie
zmartwychwstaniec	7	zmartwychwstańców
zmarzluch	7	zmarzluchów
znachor	7	znachorów
zorza	3	zórz
zwiecha	gen_sg	zwiec- like braha	7	zwiechy
ząb	2	zęba
zło	8	złem
złodziej	3	złodziei	7	złodziei
złotogłów	1	złotogłowie	2	złotogłowia	3	złotogłowi	4	złotogłowiowi	5	złotogłowiom	7	złotogłowie	9	złotogłowami	11	złotogłowach
zły	1	źli
ćma	3	ciem
łabądź	gen_sg	łabędzi- like gospodarz	6	łabędzia
łajdak	7	łajdaków
łapciuch	7	łapciuchów
łapownik	7	łapowników
łasuch	7	łasuchów
ławnik	7	ławników
łeb	4	łbu
łeż	gen_sg	łż- like moc
łowca-zbieracz	2	łowcy-zbieraczy
ścierciałka	7	ścierciałki
ślepie	gen_sg	ślepi- like preliminaria
śmieciuch	7	śmieciuchów
śmierdziel	7	śmierdzieli
śmierdziuch	7	śmierdziuchów
śmieć	gen_sg	śmieci- like dudy
świat	2	świata	4	światu
światło	10	świetle
świekier	gen_sg	świekr- like patron
świntuch	7	świntuchów
święto	3	świąt
świętoszek	7	świętoszków
żeleźce	3	żeleziec
żeniec	7	żeńców	12	żeńcze
żołdak	7	żołdaków
żołądź	gen_sg	żołędzi- like gospodarz	lemma	żołądź- like obraz
żydzisko	8	żydiskiem
żąp	6	żąp
"#,
    ),
};
