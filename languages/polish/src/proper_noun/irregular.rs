//! What no declension gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`gen_sg`, `beatles- like zachariasz`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 41 stems, 357 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"abel	1	able
abimelek	1	abimelekowie
aguś	3	aguś	7	aguś
aleksandra	3	aleksander	7	aleksandry
anafielas	2	anafielasu
anatol	2	anatoli	6	anatoli
anschluss	2	anschlussu
anszlus	2	anszlusu
ateneum	2	ateneum	4	ateneum	8	ateneum	10	ateneum
barbados	2	barbadosu
barszcze	3	barszczy
bazylea-miasto	10	bazylei-mieście
bazylea-okręg	2	bazylei-okręgu	6	bazyleę-okręg	8	bazyleą-okręgiem
bbwr	2	bbwr-u
beatlesi	gen_sg	beatles- like zachariasz
beneluks	2	beneluksu
benelux	gen_sg	beneluks- like zachariasz	2	beneluksu	6	benelux
bethke	gen_sg	bethke- like świętokrzyskie	nom_sg	bethke- like zachariasz	6	bethkego
białystok	2	białegostoku	4	białemustokowi	8	białymstokiem	10	białymstoku
bielce	3	bielec
bliźnięta	3	bliźniąt	5	bliźniętom	7	bliźnięta
bondzio	2	bondzi
brześć	6	brześć
brzeźce	3	brzeziec	7	brzeźce
bóbr	10	bobrze	12	bobrze
bóg	4	bogu	12	boże
bądzio	2	bądzi
centrolew	2	centrolewu
chmielnicki	6	chmielnicki
chodecz	6	chodecz
choszczno	10	choszcznie
chróst	10	chróscie	12	chróscie
czarnogłów	10	czarnogłowiu	12	czarnogłowiu
czarnolas	2	czarnolasu
drzewce	3	drzewiec
dżepetto	4	dżepettowi	6	dżepetta
exodus	2	exodusu
ełk	8	ełkiem
fajfer	1	feiferowie
faraday	9	faradaymi
frania	12	franio
frydek-mistek	6	frydek-mistek
ganges	2	gangesu
genia	3	geń
gestapo	4	gestapu
gniew	2	gniewu
gniewce	3	gniewiec
gołdap	2	gołdapi	4	gołdapi	8	gołdapią	10	gołdapi	12	gołdapi
gołąb	gen_sg	gołębi- like zachariasz	pl	gołębiowie- like zachariasz
grozny	6	grozny
grudzień	gen_sg	grudni- like zachariasz	pl	grudniowie- like zachariasz
grzesiek	1	grześki
grądzkie	3	grądzkich	5	grądzkim
gwiazda	4	gwieździe	10	gwieździe
głódź	gen_sg	głodzi- like zachariasz	pl	głodziowie- like zachariasz
hamas	2	hamasu
honduras	2	hondurasu
horyniec	2	horyńcu
huszcza	7	husczów
indus	2	indusu
inowłódz	gen_sg	inowłodz- like zachariasz	6	inowłódz
jagna	3	jagien	7	jagny
jagoda	3	jagód	7	jagody
jarząb	gen_sg	jarząbi- like zachariasz
jasło	4	jasłu
jelcz-laskowice	2	jelcza-laskowic	4	jelczowi-laskowicom	6	jelcz-laskowice	8	jelczem-laskowicami	10	jelczu-laskowicach	12	jelczu-laskowice
jerycho	10	jerychu
jessica	1	jessiki	2	jessiki	3	jessic	7	jessiki
jola	12	jolu
jorg	1	jorgi
jurzec	gen_sg	jurc- like zachariasz	pl	jurcowie- like zachariasz
justynian	1	justynianie
kadyks	2	kadyksu
kamerun	2	kamerunu
karaczew	2	karaczewu
kawula	7	kawulowie
kikół	6	kikół
klewań	gen_sg	klewa- like ania	6	klewań	12	klewani
kluż-napoka	2	klużu-napoki	6	kluż-napokę
kocój	gen_sg	kocoj- like zachariasz
komory	2	komorów	4	komorom	8	komorami	10	komorach
kongres	2	kongresu
korab	gen_sg	korabi- like zachariasz
korfanty	1	korfanty
kozdój	gen_sg	kozdoj- like zachariasz
koziołeczek	6	koziołeczka
końskie	3	końskich	5	końskim
kościug	8	kościugiem
kościół	10	kościele	12	kościele
krasny	1	kraśni
krasnystaw	2	krasnegostawu	4	krasnemustawowi	8	krasnymstawem	10	krasnymstawie
kropywnycki	6	kropywnycki
krosno	10	krośnie
krzyżtopór	2	krzyżtoporu
kulasa	10	kulase
kupś	1	kupśowie	3	kupśów
kuzia	12	kuziu
kwiecień	gen_sg	kwietni- like zachariasz	pl	kwietniowie- like zachariasz
kędzierzyn-koźle	6	kędzierzyn-koźle	12	kędzierzynie-koźlu
lacjum	2	lacjum	4	lacjum	8	lacjum	10	lacjum
laos	2	laosu
lew	4	lwu	10	lwie	12	lwie
lipnica	2	lipnicy	4	lipnicy	10	lipnicy
luwr	2	luwru
machay	9	machaymi
maciek	gen_sg	maćk- like zachariasz	pl	maćki- like zachariasz
maja	3	maj	12	maju
majkop	2	majkopu
mamla	7	mamlowie
mauritius	2	mauritiusu
mazowsze	4	mazowszu	10	mazowszu
mańka	3	maniek
mikołajec	1	mikołajcowie	3	mikołajców
mikulec	1	mikulcowie	3	mikulców
namięta	1	namięci
narew	2	narwi	4	narwi	6	narew	8	narwią
nawarra	4	nawarze	10	nawarze
niemen	6	niemen	10	niemnie	12	niemnie
niger	2	nigru	6	niger	10	nigrze
nisko	8	niskem
ob	2	obu
obed	1	obedy
obiegły	8	obiegłemu
olesno	10	oleśnie
olimp	2	olimpu
onz	2	onz-etu	4	onz-etowi	8	onz-etem	10	onz-ecie	12	onz-ecie
orzeł	gen_sg	orł- like zachariasz	pl	orłowie- like zachariasz
ostróda	0	ostróda
owernia-rodan-alpy	2	owernii-rodanu-alp	4	owernii-rodanowi-alpom	6	owernię-rodan-alpy	8	owernią-rodanem-alpami	10	owernii-rodanie-alpach	12	owernio-rodanie-alpy
oślizły	1	ośliźli
paczków	4	paczkowu	12	paczków
pendżab	2	pendżabu
piegsa	7	piegsowie
piegza	7	piegzowie
pinokio	12	pinokio
pireus	2	pireusu
pięcioksiąg	2	pięcioksięgu	4	pięcioksięgowi	8	pięcioksięgiem	10	pięcioksięgu	12	pięcioksięgu
plocke	gen_sg	plocke- like świętokrzyskie	nom_sg	plocke- like zachariasz	6	plockego
podźródła	gen_sg	podźródł- like zachariasz	3	podźródeł	7	podźródła
poldzio	13	poldzie
popasna	4	popaśnie	10	popaśnie
postół	1	postółowie
praga-południe	2	pragi-południe	4	pradze-południe	8	pragą-południe	10	pradze-południe
praga-północ	2	pragi-północ	4	pradze-północ	6	pragę-północ	8	pragą-północ	10	pradze-północ	12	prago-północ
prosna	4	prośnie	10	prośnie
przedecz	6	przedecz
przemyślida	1	przemyślidzi
puchacze	3	puchaczy
puchaczów	12	puchaczów
pęgiel	0	pęgiel
płowdiw	2	płowdiwu
quebec	8	quebekiem
radtke	gen_sg	radtke- like świętokrzyskie	nom_sg	radtke- like zachariasz	6	radtkego
reksio	1	reksie	7	reksie
renesans	2	renesansu
rodos	2	rodosu
romeo	10	romeo	12	romeo
rościsław	1	rośicsławowie
rychwał	6	rychwał
rydułtowy	3	rydułtów	7	rydułtowy
ryć	3	ryci
rzeczpospolita	2	rzeczypospolitej	4	rzeczypospolitej	8	rzecząpospolitą	10	rzeczypospolitej	12	rzeczypospolita
róża	2	róży	4	róży	10	róży
saksonia-anhalt	2	saksonii-anhaltu	6	saksonię-anhalt
salaspils	2	salaspilsu
siedlce	3	siedlec
sierpień	1	sierpniowie	3	sierpniów
skarżysko-kamienna	2	skarżyska-kamiennej	4	skarżysku-kamiennej	6	skarżysko-kamienną	10	skarżysku-kamiennej
sok	8	sok-iem
sońka	3	soniek
stare	8	starym	10	starym
stańko	10	stańku	12	stańku
sterdyń	gen_sg	sterdy- like ania	6	sterdyń	12	sterdyni
strojk	8	strojkiem
styczeń	gen_sg	styczni- like zachariasz	pl	styczniowie- like zachariasz
suchy	1	susi
sudak	2	sodaka
suva	6	suva	8	suvę
szajsung	6	szajsunga
szczerbo	4	szczerbą
szczęsny	1	szczęśni
szerszeń	3	szerszeni
szlachta	4	szlacie
szlezwik-holsztyn	2	szlezwika-holsztynu	6	szlezwik-holsztyn
szmygiel	0	szmygiel
sól	gen_sg	sol- like bydgoszcz	6	sól
tag	8	tagiem
tanew	2	tanwi	4	tanwi	6	tanew	8	tanwią
tarnopol	2	ternopola
tczew	2	tczewu
teksas	2	teksasu
tonia	12	tonio
trypolis	2	trypolisu
trójmiasto	10	trójmieście
tunis	2	tunisu
turnau	13	turnau
tyber	2	tybru
tyflis	2	tyflisu
tygrys	2	tygrysu
tytus	gen_sg	tytus- like zachariasz
uefa	gen_sg	uef-- like dąbrowa
ujazd	10	ujeździe	12	ujeździe
vantaa	gen_sg	vant- like dąbrowa
wabia	gen_sg	wabi- like dąbrowa
wag	8	wagiem
walne	8	walnym	10	walnym
wicher	10	wichperze
wiedeń	2	wiednia	4	wiedniowi	8	wiedniem	10	wiedniu	12	wiedniu
wielkanoc	gen_sg	wielkanoc- like bydgoszcz	3	wielkanocy
witt	8	witta	10	wicie	12	wicie
wkra	3	wkier
wlizło	4	wciźle
wodzisław	2	wodzisławia
wowk	8	wowkiem	10	wowku	12	wowku
wołk	8	wołkiem
wrzesień	gen_sg	wrześni- like zachariasz	pl	wrześniowie- like zachariasz
wróż	1	wróżowie	3	wróżów
włochy	11	włoszech
youtube	10	youtubie	12	youtubie
zamość	6	zamość
zbowid	10	zbowid-zie	12	zbowid-zie
zbyszek	6	zbyszka
zdrój	2	zdroju
łagiewka	7	łagiewkowie
łemkini	gen_sg	łemki- like ania	12	łemkini
łódź	2	łodzi	4	łodzi	8	łodzią	10	łodzi	12	łodzi
łągiewka	7	łągiewkowie
śmigus-dyngus	1	śmigusy-dyngusy	6	śmigus-dyngus	7	śmigusy-dyngusy	13	śmigusy-dyngusy
świteź	2	świtezi	4	świtezi	8	świtezią	10	świtezi	12	świtezi
żmudź	2	żmudzi	4	żmudzi	8	żmudzią	10	żmudzi	12	żmudzi
żółkiew	2	żółkwi	4	żółkwi	8	żółkwią
"#,
    ),
};
