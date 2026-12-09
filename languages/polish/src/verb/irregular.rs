//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`impersonal`, `bież- like baczyć`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 13 stems, 609 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"biec	impersonal	bież- like baczyć
braknąć	past_1_f	brakłoby- like mdlić	22	brakłoby	25	brakłoby
brechać	2	breszemy
brzechać	2	brzeszemy
być	1	jestem	2	jesteśmy	3	jesteś	5	jest	6	są	38	bądźmy	39	bądź	40	bądźcie	44	będący	46	będąc
bóść	2	bodziemy	10	bodliśmy	43	bodzono	45	bodzony	48	bodzenie
capać	38	capajmy
chcieć	2	chcemy
chichotać	2	chichoczemy
chrobotać	2	chroboczemy
chrzęścieć	1	chrzęszczę	48	chrzęszczenie
chybotać	2	chyboczemy
chłeptać	2	chłepczemy
chłodnąć	17	chłódł
ciąć	2	tniemy
czeznąć	2	czeźniemy	7	czeznąłem	10	czeźliśmy	48	czeźnięcie
deptać	2	depczemy
doczekiwać	2	doczekujemy
doczołgiwać	2	doczołgujemy
dorozumieć	38	dorozummy
doskakiwać	2	doskakujemy
dostroić	2	dostrojemy
doszukiwać	2	doszukujemy
dosłuchiwać	2	dosłuchujemy
dosłyszeć	48	dosłyszanie
dreptać	2	drepczemy
gdakać	2	gdaczemy
gruchotać	2	gruchoczemy
grzechotać	2	grzechoczemy
grześć	2	grzebiemy	10	grzebliśmy	43	grzebiono	45	grzebiony	48	grzebienie
grząźć	2	grzęziemy	10	grzęźliśmy	43	grzęziono	48	grzęzienie
gzić	38	gzijmy
głuchnąć	8	głuchnąłam
głębić	38	głąbmy
iść	10	szliśmy	48	iście
krakać	2	kraczemy
krzywoprzysiąc	impersonal	krzywoprzysięż- like baczyć
kupać	7	kupåłëm	14	kupało
kupśéć	45	kupśóny	47	kupśïwsy
kwakać	2	kwaczemy
kłóć	2	kolemy
lec	43	lęgnięto
legiwać	2	legujemy
mamlać	38	mamlajmy
miauczeć	10	miauczaliśmy
mieć	2	mamy	38	miejmy	39	miej	40	miejcie
moknąć	17	mókł
nabrzmieć	38	zabrzmijmy
nadedrzeć	7	naddarłem	8	naddarłam	9	naddarłom	10	nadedarliśmy	11	naddarłyśmy	12	naddarłeś	13	naddarłaś	14	naddarłoś	16	naddarłyście	17	naddarł	18	naddarła	19	naddarło	21	naddarły	22	naddarłbym	23	naddarłabym	24	naddarłobym	26	naddarłybyśmy	27	naddarłbyś	28	naddarłabyś	29	naddarłobyś	31	naddarłybyście	32	naddarłby	33	naddarłaby	34	naddarłoby	36	naddarłyby
nadmuchiwać	2	nadmuchujemy
nadskakiwać	2	nadskakujemy
nagiąć	47	nagnąwszy
nagryzmolić	7	nagryzmoliłem	8	nagryzmoliłam	9	nagryzmoliłom	10	nagryzmoliśmy	11	nagryzmoliłyśmy	12	nagryzmoliłeś	13	nagryzmoliłaś	14	nagryzmoliłoś	16	nagryzmoliłyście	17	nagryzmolił	18	nagryzmoliła	19	nagryzmoliło	21	nagryzmoliły	22	nagryzmoliłbym	23	nagryzmoliłabym	24	nagryzmoliłobym	26	nagryzmoliłybyśmy	27	nagryzmoliłbyś	28	nagryzmoliłabyś	29	nagryzmoliłobyś	31	nagryzmoliłybyście	32	nagryzmoliłby	33	nagryzmoliłaby	34	nagryzmoliłoby	36	nagryzmoliłyby
naobiecywać	2	naobiecujemy
naskakiwać	2	naskakujemy
nasłuchiwać	2	nasłuchujemy
obciec	48	obcieknięcie
obeschnąć	17	obsechł	47	obsechłszy
obeżreć	10	obżarliśmy	43	obżarto	45	obżarty	47	obżarłszy	48	obżarcie
obryzgiwać	2	obryzgujemy
obsikiwać	2	obsikujemy
obstąpić	38	dostąpmy
obszukiwać	2	obszukujemy
obsługiwać	2	obsługujemy
obtłukiwać	2	obtłukujemy
obwisnąć	38	obwisnijmy
obwąchiwać	2	obwąchujemy
obłąkiwać	2	obłąkujemy
obściskiwać	2	obściskujemy
obślizgiwać	2	obślizgujemy
oczekiwać	2	oczekujemy
odbiurokratyzowywać	2	odbiurokratyzowujemy
odchrząkiwać	5	odchrząkuje
odczekiwać	2	odczekujemy
odczołgiwać	2	odczołgujemy
odewrzeć	10	otwarliśmy	45	otwarty	47	otwarłszy	48	otwarcie
odkaszleć	10	odkaszlaliśmy	48	odkaszlanie
odkaszliwać	2	odkaszlujemy
odkochiwać	2	odkochujemy
odpryskiwać	2	odpryskujemy
odrosnąć	past_1_m	odrósł- like zakwitnąć
odrzec	43	odrzeknięto	47	odrzeknąwszy
odskakiwać	2	odskakujemy
odszczekiwać	2	odszczekujemy
odszukiwać	2	odszukujemy
odsługiwać	2	odsługujemy
odtajnić	38	odtajnijmy
odzyskiwać	2	odzyskujemy
ofukiwać	2	ofukujemy
oklaskiwać	2	oklaskujemy
okrajać	45	okrajanyy
okrzykiwać	2	okrzykujemy
opryskiwać	2	opryskujemy
opukiwać	2	opukujemy
opłakiwać	2	opłakujemy
opłukiwać	2	opłukujemy
oskarżyć	47	oksarżywszy
oszukiwać	2	oszukujemy
osłuchiwać	2	osłuchujemy
otworzyć	impersonal	otwar- like ogarnąć
oślepnąć	45	oślepły
pachnieć	2	pachniemy
paplotać	2	paploczemy
plątać	2	plączemy
podeschnąć	17	podsechł	47	podsechłszy
podkochiwać	2	podkochujemy
podskakiwać	2	podskakujemy
podżec	6	podżegnią	38	podżeżmy
pofrunąć	38	pofrunijmy
pogrzebać	38	pogrzebajmy
pogrześć	2	pogrzebiemy	10	pogrzebliśmy	38	pogrzebmy	43	pogrzebiono	45	pogrzebiony	47	pogbrzebłszy	48	pogrzebienie
pojrzeć	38	pójrzmy
pojękiwać	2	pojękujemy
pokrzykiwać	2	pokrzykujemy
pomieszkiwać	2	pomieszkujemy
pomrzeć	45	pomarły
popatrzyć	7	popatrzyłem	8	popatrzyłam	9	popatrzyłom	10	popatrzaliśmy	11	popatrzyłyśmy	12	popatrzyłeś	13	popatrzyłaś	14	popatrzyłoś	16	popatrzyłyście	17	popatrzył	18	popatrzyła	19	popatrzyło	21	popatrzyły	22	popatrzyłbym	23	popatrzyłabym	24	popatrzyłobym	26	popatrzyłybyśmy	27	popatrzyłbyś	28	popatrzyłabyś	29	popatrzyłobyś	31	popatrzyłybyście	32	popatrzyłby	33	popatrzyłaby	34	popatrzyłoby	36	popatrzyłyby	43	popatrzano
popaść	45	popanięty
popłakiwać	2	popłakujemy
posikiwać	2	posikujemy
posiąść	45	posiądniętyy
poszczekiwać	2	poszczekujemy
poszukiwać	2	poszukujemy
posługiwać	2	posługujemy
potakiwać	2	potakujemy
potknąć	2	potkniemy	10	potknęliśmy	43	potknięto	48	potknięcie
powieść	47	powiódłwszy
powydawać	47	powydawszy
powyłamywać	2	powyłamujemy
powziąć	2	poweźmiemy
pozyskiwać	2	pozyskujemy
połazić	7	połaziłem	8	połaziłam	9	połaziłom	10	opłaziliśmy	11	połaziłyśmy	12	połaziłeś	13	połaziłaś	14	połaziłoś	16	połaziłyście	17	połaził	18	połaziła	19	połaziło	21	połaziły	22	połaziłbym	23	połaziłabym	24	połaziłobym	26	połaziłybyśmy	27	połaziłbyś	28	połaziłabyś	29	połaziłobyś	31	połaziłybyście	32	połaziłby	33	połaziłaby	34	połaziłoby	36	połaziłyby
połyskiwać	2	połyskujemy
poślizgiwać	2	poślizgujemy
przeboleć	10	przebolałliśmy
przebóść	2	przebodziemy	10	przebodliśmy	43	przebodziono	45	przebodziony	48	przebodzenie
przebąkiwać	2	przebąkujemy
przebłagiwać	2	przebłagujemy
przeczekiwać	2	przeczekujemy
przeczołgiwać	2	przeczołgujemy
przekrzykiwać	2	przekrzykujemy
przelecieć	47	przeleciwszy
przenieść	47	preniósłszy
przepaść	45	przepadły
przepłukiwać	2	przepłukujemy
przeschnąć	17	przesechł	47	przesechłszy
przeskakiwać	2	przeskakujemy
przeszukiwać	2	przeszukujemy
przewidzieć	43	przwidziano
prześlizgiwać	2	prześlizgujemy
przyczołgiwać	2	przyczołgujemy
przygwoździć	38	przygwóźdźmy
przyklaskiwać	2	przyklaskujemy
przylać	1	przeleję	6	przyleją
przyozdobić	7	przyozdobiłem	8	przyodzobiłam	12	przyozdobiłeś	17	przyozdobił	22	przyozdobiłbym	27	przyozdobiłbyś	32	przyozdobiłby
przyrównywać	2	przyrównujemy	45	przyrównywanyy
przyschnąć	17	przysechł	47	przysechłszy
przysiąc	impersonal	przysięż- like baczyć
przyskakiwać	2	przyskakujemy
przysługiwać	2	przysługujemy
przytakiwać	2	przytakujemy
przytaknąć	47	przytaknąwszy
przytrzaskiwać	2	przytrzaskujemy
przywiązać	47	przywiązano
przyśnić	38	śnijmy
próć	2	porzemy	38	pórzmy
pójść	10	poszliśmy	47	poszedłszy
pęknąć	47	pęknąwszy
płakać	2	płaczemy
płukać	2	płuczemy
rechotać	2	rechoczemy
rozbroić	2	rozbrojemy
rozbryzgiwać	2	rozbryzgujemy
rozbłyskiwać	2	rozbłyskujemy
rozejrzeć	7	rozejrzałem	8	rozejrzałam	9	rozejrzałom	10	rozejrzeliliśmy	11	rozejrzałyśmy	12	rozejrzałeś	13	rozejrzałaś	14	rozejrzałoś	16	rozejrzałyście	17	rozejrzał	18	rozejrzała	19	rozejrzało	21	rozejrzały	22	rozejrzałbym	23	rozejrzałabym	24	rozejrzałobym	26	rozejrzałybyśmy	27	rozejrzałbyś	28	rozejrzałabyś	29	rozejrzałobyś	31	rozejrzałybyście	32	rozejrzałby	33	rozejrzałaby	34	rozejrzałoby	36	rozejrzałyby
rozeschnąć	17	rozsechł	47	rozsechłszy
rozgałęzić	1	rozgałęzię
rozkochiwać	2	rozkochujemy
rozlokowywać	2	rozlokowujemy
rozmoknąć	17	rozmókł	47	rozmókłszy
rozpiąć	47	pozpiąwszy
rozpryskiwać	2	rozpryskujemy
rozpłakiwać	2	rozpłakujemy
roztrzaskiwać	2	roztrzaskujemy
roztworzyć	impersonal	roztwar- like ogarnąć
róść	1	rostę	2	rościemy	7	rósłem	10	rośliśmy	48	roście
schnąć	17	sechł
sczeznąć	8	szcezłam	10	sczeźliśmy	47	szcezłszy
skakać	2	skaczemy
skomleć	38	skomlijmy
skrzepnąć	38	skzrepnijmy
snąć	1	snę	2	śniemy	6	sną	43	śnięto	44	snący	46	snąc	48	śnięcie
spać	2	śpimy
spiąć	2	zepniemy
spojrzeć	38	spójrzmy
spryskiwać	2	spryskujemy
sprząc	47	sprzężywszy
spuścić	10	spuszczaliśmy
spłukiwać	2	spłukujemy
strząść	38	strzęśmy
szczebiotać	2	szczebioczemy
szeptać	2	szepczemy
słać	2	ślemy
słuchiwać	2	słuchujemy
sługiwać	2	sługujemy
uaktywnić	38	impuaktywnijmy
uatrakcyjnić	38	uatrakcyjnijmy
ubłagiwać	2	ubłagujemy
uchwalać	38	uchwalmy
ugiąć	47	ugnąwszy
ugrząźć	2	ugrzęziemy	10	ugrzęźliśmy	43	ugrzęziono	48	ugrzęzienie
ukraść	48	ukradnięcie
umizgiwać	2	umizgujemy
umrzeć	45	umarły
upaść	45	upadły
uschnąć	17	usechł	47	usechłszy
uskakiwać	2	uskakujemy
usterkiwać	2	usterkujemy
uszczykiwać	2	uszczykujemy
usłać	2	uścielemy
usługiwać	2	usługujemy
utajnić	38	utajnijmy
utyskiwać	2	utyskujemy
utłukiwać	2	utłukujemy
uwięznąć	2	uwięźniemy	6	uwiązną	10	uwięźliśmy	43	uwięźnięto	48	uwięźnięcie
uzyskiwać	2	uzyskujemy
wczołgiwać	2	wczołgujemy
weselić	43	wesolono	48	wesolenie
więznąć	2	więźniemy	10	więźliśmy	43	więźnięto	48	więźnięcie
wklęsnąć	past_1_m	wkląsł- like zakwitnąć
wniść	10	weszliśmy	47	wszedłszy	48	wniście
wrzeć	1	wrę	38	wrzyjmy
wskakiwać	2	wskakujemy
wskrzesnąć	10	wskrzesliśmy
wspiąć	2	wespniemy
wstrzykiwać	2	wstrzykujemy
wstąpić	38	spowolnijmy
wsłuchiwać	2	wsłuchujemy
wybłyskiwać	2	wybłyskujemy
wycofywać	2	wycofujemy
wyczekiwać	2	wyczekujemy
wyczołgiwać	2	wyczołgujemy
wydmuchiwać	2	wydmuchujemy
wydmuchywać	2	wydmuchujemy
wykląć	47	wyklnąwszy
wykrzykiwać	2	wykrzykujemy
wylegiwać	2	wylegujemy
wylesić	38	wyleśmy
wymachiwać	2	wymachujemy
wymigiwać	2	wymigujemy
wymiętolić	38	miętolmy
wypomnieć	45	ywomniany
wypstrykiwać	2	wypstrykujemy
wypłukiwać	2	wypłukujemy
wyschnąć	past_1_m	wysechł- like zakwitnąć
wyskakiwać	2	wyskakujemy
wystukiwać	2	wystukujemy
wyswobodzić	6	wyswobodzi
wyszarpać	45	wyszarpanyy
wyszczekiwać	2	wyszczekujemy
wyszukiwać	2	wyszukujemy
wysłuchiwać	2	wysłuchujemy
wysługiwać	2	wysługujemy
wytryskiwać	2	wytryskujemy
wytłukiwać	2	wytłukujemy
wywąchiwać	2	wywąchujemy
wyzyskiwać	2	wyzyskujemy
wyłgiwać	2	wyłgujemy
wyłuskiwać	2	wyłuskujemy
wyślizgiwać	2	wyślizgujemy
wzdąć	2	wezdmiemy
wziąć	38	weźmy
wślizgiwać	2	wślizgujemy
zabraknąć	past_1_f	zabrakłoby- like mdlić	22	zabrakłoby	25	zabrakłoby
zachrzęścieć	1	zachrzęszczę	47	zachrzęściwszy	48	zachrzęszczenie
zająkiwać	2	zająkujemy
zaklęsnąć	past_1_m	zakląsł- like zakwitnąć
zakochiwać	2	zakochujemy
zakrzykiwać	2	zakrzykujemy
zalesić	38	zaleśmy
zaląc	45	zalęgnięty	48	zalęgnięcie
zamachiwać	2	zamachujemy
zamieszkiwać	2	zamieszkujemy
zaniknąć	45	zanikły
zaplątać	43	zaplątono
zapędzić	45	zapędzonyy
zapłakiwać	2	zapłakujemy
zarzec	43	zarzeknięto	47	zarzeknąwszy
zaschnąć	17	zasechłł	47	zasechłszy
zaskakiwać	2	zaskakujemy
zasługiwać	2	zasługujemy
zatrzaskiwać	2	zatrzaskujemy
zawieść	past_1_m	zawiódł- like zakwitnąć
zbladnąć	10	zbledliśmy	38	zblednijmy	48	zblednięcie
zbłąkiwać	2	zbłąkujemy
zdmuchiwać	2	zdmuchujemy
zechcieć	2	zechcemy	48	zechcenie
zemleć	2	zmielemy	10	zmełliśmy	43	zmielono	45	zmielony	47	zmieliwszy	48	zmielenie
zeprzeć	10	sparliśmy	43	sparto	45	sparty	47	sparłszy	48	sparcie
zepsuć	47	zepsuto
zeschnąć	past_1_m	zsechł- like zakwitnąć
zeskakiwać	2	zeskakujemy
zeszyć	1	zszyję	6	zeszyją
zetrzeć	10	starliśmy	43	starto	45	starty	47	starłszy	48	starcie
ześlizgiwać	2	ześlizgujemy
zgnić	45	zgniły
zgromadzić	0	zgromadzic	1	zgromadzę	2	zgromadzimy	3	zgromadzisz	4	zgromadzicie	5	zgromadzi	6	zgromadzą	7	zgromadziłem	8	zgromadziłam	9	zgromadziłom	10	zgromadziliśmy	11	zgromadziłyśmy	12	zgromadziłeś	13	zgromadziłaś	14	zgromadziłoś	15	zgromadziliście	16	zgromadziłyście	17	zgromadził	18	zgromadziła	19	zgromadziło	20	zgromadzili	21	zgromadziły	22	zgromadziłbym	23	zgromadziłabym	24	zgromadziłobym	25	zgromadzilibyśmy	26	zgromadziłybyśmy	27	zgromadziłbyś	28	zgromadziłabyś	29	zgromadziłobyś	30	zgromadzilibyście	31	zgromadziłybyście	32	zgromadziłby	33	zgromadziłaby	34	zgromadziłoby	35	zgromadziliby	36	zgromadziłyby	38	zgromadźmy	39	zgromadź	40	zgromadźcie	47	zgromadziwszy	48	zgromadzenie
zląc	2	zlękniemy	10	zlękliśmy	43	zlęknięto	45	zlęknięty	48	zlęknięcie
zmartwychpowstać	6	powstaną
zmoknąć	7	zmókłem	47	zmókłszy
zrozumieć	38	zrozummy
zyskiwać	2	zyskujemy
zżąć	2	zeżniemy
łachotać	2	łachoczemy
łómać	7	łómåłëm	14	łómało	44	łóńący	46	łóńąc
ściąć	2	zetniemy
śmieć	6	śmią
świerzbić	10	świerzbieliśmy	43	świerzbiano
żec	2	żżemy	7	żegłem	10	żgliśmy	12	żegłeś	17	żegł	22	żegłbym	27	żegłbyś	32	żegłby	43	żżono	45	żżony	48	żżenie
"#,
    ),
};
