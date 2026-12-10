//! What no conjugation gives a word, as the dictionary writes it: a line per word,
//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):
//! the slot's name and the stem with the ending table its slot's cells are
//! built with (`converb_neg_abil_doubled`, `altına sıçamaya sıçamaya- like almak`), then each listed form, by its cell's number (see
//! `super::cell`), all tab-separated. They are the answer for that word.

use flexion::Irregular;
use std::borrow::Cow;

/// 204 stems, 220 forms.
pub(super) const IRREGULAR: Irregular<'static> = Irregular {
    table: Cow::Borrowed(
        r#"altına sıçmak	converb_neg_abil_doubled	altına sıçamaya sıçamaya- like almak	converb_neg_plain_doubled	altına sıçmaya sıçmaya- like almak	899	altına sıça sıça	908	altına sıçabile sıçabile
altını çizmek	converb_neg_abil_doubled	altını çizemeye çizemeye- like almak	converb_neg_plain_doubled	altını çizmeye çizmeye- like almak	899	altını çize çize	908	altını çizebile çizebile
amuda kalkmak	converb_neg_abil_doubled	amuda kalkamaya kalkamaya- like almak	converb_neg_plain_doubled	amuda kalkmaya kalkmaya- like almak	899	amuda kalka kalka	908	amuda kalkabile kalkabile
aşık attırmak	converb_neg_abil_doubled	aşık attıramaya attıramaya- like almak	converb_neg_plain_doubled	aşık attırmaya attırmaya- like almak	899	aşık attıra attıra	908	aşık attırabile attırabile
bahis oynamak	converb_neg_abil_doubled	bahis oynayamaya oynayamaya- like almak	converb_neg_plain_doubled	bahis oynamaya oynamaya- like almak	899	bahis oynaya oynaya	908	bahis oynayabile oynayabile
bağdaş kurmak	converb_neg_abil_doubled	bağdaş kuramaya kuramaya- like almak	converb_neg_plain_doubled	bağdaş kurmaya kurmaya- like almak	899	bağdaş kura kura	908	bağdaş kurabile kurabile
başından savmak	converb_neg_abil_doubled	başından savamaya savamaya- like almak	converb_neg_plain_doubled	başından savmaya savmaya- like almak	899	başından sava sava	908	başından savabile savabile
bokunda boncuk bulmak	converb_neg_abil_doubled	bokunda boncuk bulamaya bulamaya- like almak	converb_neg_plain_doubled	bokunda boncuk bulmaya bulmaya- like almak	899	bokunda boncuk bula bula	908	bokunda boncuk bulabile bulabile
boy ölçüşmek	converb_neg_abil_doubled	boy ölçüşemeye ölçüşemeye- like almak	converb_neg_plain_doubled	boy ölçüşmeye ölçüşmeye- like almak	899	boy ölçüşe ölçüşe	908	boy ölçüşebile ölçüşebile
boyun eğmek	converb_neg_abil_doubled	boyun eğemeye eğemeye- like almak	converb_neg_plain_doubled	boyun eğmeye eğmeye- like almak	899	boyun eğe eğe	908	boyun eğebile eğebile
burmak	0	burırım
burnunu sokmak	converb_neg_abil_doubled	burnunu sokamaya sokamaya- like almak	converb_neg_plain_doubled	burnunu sokmaya sokmaya- like almak	899	burnunu soka soka	908	burnunu sokabile sokabile
burun bükmek	converb_neg_abil_doubled	burun bükemeye bükemeye- like almak	converb_neg_plain_doubled	burun bükmeye bükmeye- like almak	899	burun büke büke	908	burun bükebile bükebile
burun kıvırmak	converb_neg_abil_doubled	burun kıvıramaya kıvıramaya- like almak	converb_neg_plain_doubled	burun kıvırmaya kıvırmaya- like almak	899	burun kıvıra kıvıra	908	burun kıvırabile kıvırabile
bükmek	0	bükirim
büyük söz söylemek	converb_neg_abil_doubled	büyük söz söyleyemeye söyleyemeye- like almak	converb_neg_plain_doubled	büyük söz söylemeye söylemeye- like almak	899	büyük söz söyleye söyleye	908	büyük söz söyleyebile söyleyebile
dallandırıp budaklandırmak	converb_neg_abil_doubled	dallandırıp budaklandıramaya budaklandıramaya- like almak	converb_neg_plain_doubled	dallandırıp budaklandırmaya budaklandırmaya- like almak	899	dallandırıp budaklandıra budaklandıra	908	dallandırıp budaklandırabile budaklandırabile
diz çökmek	converb_neg_abil_doubled	diz çökemeye çökemeye- like almak	converb_neg_plain_doubled	diz çökmeye çökmeye- like almak	899	diz çöke çöke	908	diz çökebile çökebile
dize gelinmek	converb_neg_abil_doubled	dize gelinemeye gelinemeye- like almak	converb_neg_plain_doubled	dize gelinmeye gelinmeye- like almak	899	dize geline geline	908	dize gelinebile gelinebile
dolap çevirmek	converb_neg_abil_doubled	dolap çeviremeye çeviremeye- like almak	converb_neg_plain_doubled	dolap çevirmeye çevirmeye- like almak	899	dolap çevire çevire	908	dolap çevirebile çevirebile
duyar kasmak	converb_neg_abil_doubled	duyar kasamaya kasamaya- like almak	converb_neg_plain_doubled	duyar kasmaya kasmaya- like almak	899	duyar kasa kasa	908	duyar kasabile kasabile
dünyaya getirmek	converb_neg_abil_doubled	dünyaya getiremeye getiremeye- like almak	converb_neg_plain_doubled	dünyaya getirmeye getirmeye- like almak	899	dünyaya getire getire	908	dünyaya getirebile getirebile
ekmeğine yağ sürmek	converb_neg_abil_doubled	ekmeğine yağ süremeye süremeye- like almak	converb_neg_plain_doubled	ekmeğine yağ sürmeye sürmeye- like almak	899	ekmeğine yağ süre süre	908	ekmeğine yağ sürebile sürebile
el sıkışmak	converb_neg_abil_doubled	el sıkışamaya sıkışamaya- like almak	converb_neg_plain_doubled	el sıkışmaya sıkışmaya- like almak	899	el sıkışa sıkışa	908	el sıkışabile sıkışabile
ermeni gelini gibi kırıtmak	converb_neg_abil_doubled	ermeni gelini gibi kırıtamaya kırıtamaya- like almak	converb_neg_plain_doubled	ermeni gelini gibi kırıtmaya kırıtmaya- like almak	899	ermeni gelini gibi kırıta kırıta	908	ermeni gelini gibi kırıtabile kırıtabile
farkına varmak	converb_neg_abil_doubled	farkına varamaya varamaya- like almak	converb_neg_plain_doubled	farkına varmaya varmaya- like almak	899	farkına vara vara	908	farkına varabile varabile
fullemek	24	fullüyorum
googlelamak	24	googleliyorum
gurur duymak	converb_neg_abil_doubled	gurur duyamaya duyamaya- like almak	converb_neg_plain_doubled	gurur duymaya duymaya- like almak	899	gurur duya duya	908	gurur duyabile duyabile
gömmek	0	gömirim
görüm görmek	converb_neg_abil_doubled	görüm göremeye göremeye- like almak	converb_neg_plain_doubled	görüm görmeye görmeye- like almak	899	görüm göre göre	908	görüm görebile görebile
götünü yırtmak	converb_neg_abil_doubled	götünü yırtamaya yırtamaya- like almak	converb_neg_plain_doubled	götünü yırtmaya yırtmaya- like almak	899	götünü yırta yırta	908	götünü yırtabile yırtabile
göz boyamak	converb_neg_abil_doubled	göz boyayamaya boyayamaya- like almak	converb_neg_plain_doubled	göz boyamaya boyamaya- like almak	899	göz boyaya boyaya	908	göz boyayabile boyayabile
göz devirmek	converb_neg_abil_doubled	göz deviremeye deviremeye- like almak	converb_neg_plain_doubled	göz devirmeye devirmeye- like almak	899	göz devire devire	908	göz devirebile devirebile
göz değmek	converb_neg_abil_doubled	göz değemeye değemeye- like almak	converb_neg_plain_doubled	göz değmeye değmeye- like almak	899	göz değe değe	908	göz değebile değebile
göz dikmek	converb_neg_abil_doubled	göz dikemeye dikemeye- like almak	converb_neg_plain_doubled	göz dikmeye dikmeye- like almak	899	göz dike dike	908	göz dikebile dikebile
göz gezdirmek	converb_neg_abil_doubled	göz gezdiremeye gezdiremeye- like almak	converb_neg_plain_doubled	göz gezdirmeye gezdirmeye- like almak	899	göz gezdire gezdire	908	göz gezdirebile gezdirebile
göz önünde bulundurmak	converb_neg_abil_doubled	göz önünde bulunduramaya bulunduramaya- like almak	converb_neg_plain_doubled	göz önünde bulundurmaya bulundurmaya- like almak	899	göz önünde bulundura bulundura	908	göz önünde bulundurabile bulundurabile
gözden düşmek	converb_neg_abil_doubled	gözden düşemeye düşemeye- like almak	converb_neg_plain_doubled	gözden düşmeye düşmeye- like almak	899	gözden düşe düşe	908	gözden düşebile düşebile
gözden geçirmek	converb_neg_abil_doubled	gözden geçiremeye geçiremeye- like almak	converb_neg_plain_doubled	gözden geçirmeye geçirmeye- like almak	899	gözden geçire geçire	908	gözden geçirebile geçirebile
gözden kaybolmak	converb_neg_abil_doubled	gözden kaybolamaya kaybolamaya- like almak	converb_neg_plain_doubled	gözden kaybolmaya kaybolmaya- like almak	899	gözden kaybola kaybola	908	gözden kaybolabile kaybolabile
gözden kaçırmak	converb_neg_abil_doubled	gözden kaçıramaya kaçıramaya- like almak	converb_neg_plain_doubled	gözden kaçırmaya kaçırmaya- like almak	899	gözden kaçıra kaçıra	908	gözden kaçırabile kaçırabile
göze batmak	converb_neg_abil_doubled	göze batamaya batamaya- like almak	converb_neg_plain_doubled	göze batmaya batmaya- like almak	899	göze bata bata	908	göze batabile batabile
göze çarpmak	converb_neg_abil_doubled	göze çarpamaya çarpamaya- like almak	converb_neg_plain_doubled	göze çarpmaya çarpmaya- like almak	899	göze çarpa çarpa	908	göze çarpabile çarpabile
gözü doymak	converb_neg_abil_doubled	gözü doyamaya doyamaya- like almak	converb_neg_plain_doubled	gözü doymaya doymaya- like almak	899	gözü doya doya	908	gözü doyabile doyabile
gözüne batmak	converb_neg_abil_doubled	gözüne batamaya batamaya- like almak	converb_neg_plain_doubled	gözüne batmaya batmaya- like almak	899	gözüne bata bata	908	gözüne batabile batabile
gözünü korkutmak	converb_neg_abil_doubled	gözünü korkutamaya korkutamaya- like almak	converb_neg_plain_doubled	gözünü korkutmaya korkutmaya- like almak	899	gözünü korkuta korkuta	908	gözünü korkutabile korkutabile
gözüyle bakmak	converb_neg_abil_doubled	gözüyle bakamaya bakamaya- like almak	converb_neg_plain_doubled	gözüyle bakmaya bakmaya- like almak	899	gözüyle baka baka	908	gözüyle bakabile bakabile
gülmekten yarılmak	converb_neg_abil_doubled	gülmekten yarılamaya yarılamaya- like almak	converb_neg_plain_doubled	gülmekten yarılmaya yarılmaya- like almak	899	gülmekten yarıla yarıla	908	gülmekten yarılabile yarılabile
gülmekten çatlamak	converb_neg_abil_doubled	gülmekten çatlayamaya çatlayamaya- like almak	converb_neg_plain_doubled	gülmekten çatlamaya çatlamaya- like almak	899	gülmekten çatlaya çatlaya	908	gülmekten çatlayabile çatlayabile
harflemek	24	harfliyorum
hatırına değmek	converb_neg_abil_doubled	hatırına değemeye değemeye- like almak	converb_neg_plain_doubled	hatırına değmeye değmeye- like almak	899	hatırına değe değe	908	hatırına değebile değebile
hesaba katmak	converb_neg_abil_doubled	hesaba katamaya katamaya- like almak	converb_neg_plain_doubled	hesaba katmaya katmaya- like almak	899	hesaba kata kata	908	hesaba katabile katabile
hesap sormak	converb_neg_abil_doubled	hesap soramaya soramaya- like almak	converb_neg_plain_doubled	hesap sormaya sormaya- like almak	899	hesap sora sora	908	hesap sorabile sorabile
hiçe saymak	converb_neg_abil_doubled	hiçe sayamaya sayamaya- like almak	converb_neg_plain_doubled	hiçe saymaya saymaya- like almak	899	hiçe saya saya	908	hiçe sayabile sayabile
hüküm giymek	converb_neg_abil_doubled	hüküm giyemeye giyemeye- like almak	converb_neg_plain_doubled	hüküm giymeye giymeye- like almak	899	hüküm giye giye	908	hüküm giyebile giyebile
içi açılmak	converb_neg_abil_doubled	içi açılamaya açılamaya- like almak	converb_neg_plain_doubled	içi açılmaya açılmaya- like almak	899	içi açıla açıla	908	içi açılabile açılabile
içine doğmak	converb_neg_abil_doubled	içine doğamaya doğamaya- like almak	converb_neg_plain_doubled	içine doğmaya doğmaya- like almak	899	içine doğa doğa	908	içine doğabile doğabile
içine sıçmak	converb_neg_abil_doubled	içine sıçamaya sıçamaya- like almak	converb_neg_plain_doubled	içine sıçmaya sıçmaya- like almak	899	içine sıça sıça	908	içine sıçabile sıçabile
kalıbı dinlendirmek	converb_neg_abil_doubled	kalıbı dinlendiremeye dinlendiremeye- like almak	converb_neg_plain_doubled	kalıbı dinlendirmeye dinlendirmeye- like almak	899	kalıbı dinlendire dinlendire	908	kalıbı dinlendirebile dinlendirebile
kan ağlamak	converb_neg_abil_doubled	kan ağlayamaya ağlayamaya- like almak	converb_neg_plain_doubled	kan ağlamaya ağlamaya- like almak	899	kan ağlaya ağlaya	908	kan ağlayabile ağlayabile
kanat germek	converb_neg_abil_doubled	kanat geremeye geremeye- like almak	converb_neg_plain_doubled	kanat germeye germeye- like almak	899	kanat gere gere	908	kanat gerebile gerebile
kanı kaynamak	converb_neg_abil_doubled	kanı kaynayamaya kaynayamaya- like almak	converb_neg_plain_doubled	kanı kaynamaya kaynamaya- like almak	899	kanı kaynaya kaynaya	908	kanı kaynayabile kaynayabile
kanını emmek	converb_neg_abil_doubled	kanını ememeye ememeye- like almak	converb_neg_plain_doubled	kanını emmeye emmeye- like almak	899	kanını eme eme	908	kanını emebile emebile
kara çalmak	converb_neg_abil_doubled	kara çalamaya çalamaya- like almak	converb_neg_plain_doubled	kara çalmaya çalmaya- like almak	899	kara çala çala	908	kara çalabile çalabile
karar kılmak	converb_neg_abil_doubled	karar kılamaya kılamaya- like almak	converb_neg_plain_doubled	karar kılmaya kılmaya- like almak	899	karar kıla kıla	908	karar kılabile kılabile
keçileri kaçırmak	converb_neg_abil_doubled	keçileri kaçıramaya kaçıramaya- like almak	converb_neg_plain_doubled	keçileri kaçırmaya kaçırmaya- like almak	899	keçileri kaçıra kaçıra	908	keçileri kaçırabile kaçırabile
kolları sıvamak	converb_neg_abil_doubled	kolları sıvayamaya sıvayamaya- like almak	converb_neg_plain_doubled	kolları sıvamaya sıvamaya- like almak	899	kolları sıvaya sıvaya	908	kolları sıvayabile sıvayabile
kulak asmak	converb_neg_abil_doubled	kulak asamaya asamaya- like almak	converb_neg_plain_doubled	kulak asmaya asmaya- like almak	899	kulak asa asa	908	kulak asabile asabile
kulak kesilmek	converb_neg_abil_doubled	kulak kesilemeye kesilemeye- like almak	converb_neg_plain_doubled	kulak kesilmeye kesilmeye- like almak	899	kulak kesile kesile	908	kulak kesilebile kesilebile
kulağını bükmek	converb_neg_abil_doubled	kulağını bükemeye bükemeye- like almak	converb_neg_plain_doubled	kulağını bükmeye bükmeye- like almak	899	kulağını büke büke	908	kulağını bükebile bükebile
kumar oynamak	converb_neg_abil_doubled	kumar oynayamaya oynayamaya- like almak	converb_neg_plain_doubled	kumar oynamaya oynamaya- like almak	899	kumar oynaya oynaya	908	kumar oynayabile oynayabile
kuyruğu titretmek	converb_neg_abil_doubled	kuyruğu titretemeye titretemeye- like almak	converb_neg_plain_doubled	kuyruğu titretmeye titretmeye- like almak	899	kuyruğu titrete titrete	908	kuyruğu titretebile titretebile
kuyruğunu kısmak	converb_neg_abil_doubled	kuyruğunu kısamaya kısamaya- like almak	converb_neg_plain_doubled	kuyruğunu kısmaya kısmaya- like almak	899	kuyruğunu kısa kısa	908	kuyruğunu kısabile kısabile
kök salmak	converb_neg_abil_doubled	kök salamaya salamaya- like almak	converb_neg_plain_doubled	kök salmaya salmaya- like almak	899	kök sala sala	908	kök salabile salabile
kökünü kazımak	converb_neg_abil_doubled	kökünü kazıyamaya kazıyamaya- like almak	converb_neg_plain_doubled	kökünü kazımaya kazımaya- like almak	899	kökünü kazıya kazıya	908	kökünü kazıyabile kazıyabile
küplere binmek	converb_neg_abil_doubled	küplere binemeye binemeye- like almak	converb_neg_plain_doubled	küplere binmeye binmeye- like almak	899	küplere bine bine	908	küplere binebile binebile
kıçını yırtmak	converb_neg_abil_doubled	kıçını yırtamaya yırtamaya- like almak	converb_neg_plain_doubled	kıçını yırtmaya yırtmaya- like almak	899	kıçını yırta yırta	908	kıçını yırtabile yırtabile
kış uykusuna yatmak	converb_neg_abil_doubled	kış uykusuna yatamaya yatamaya- like almak	converb_neg_plain_doubled	kış uykusuna yatmaya yatmaya- like almak	899	kış uykusuna yata yata	908	kış uykusuna yatabile yatabile
laf işitmek	converb_neg_abil_doubled	laf işitemeye işitemeye- like almak	converb_neg_plain_doubled	laf işitmeye işitmeye- like almak	899	laf işite işite	908	laf işitebile işitebile
lafı götünden anlamak	converb_neg_abil_doubled	lafı götünden anlayamaya anlayamaya- like almak	converb_neg_plain_doubled	lafı götünden anlamaya anlamaya- like almak	899	lafı götünden anlaya anlaya	908	lafı götünden anlayabile anlayabile
lafı kıçından anlamak	converb_neg_abil_doubled	lafı kıçından anlayamaya anlayamaya- like almak	converb_neg_plain_doubled	lafı kıçından anlamaya anlamaya- like almak	899	lafı kıçından anlaya anlaya	908	lafı kıçından anlayabile anlayabile
layığını bulmak	converb_neg_abil_doubled	layığını bulamaya bulamaya- like almak	converb_neg_plain_doubled	layığını bulmaya bulmaya- like almak	899	layığını bula bula	908	layığını bulabile bulabile
maaş bağlamak	converb_neg_abil_doubled	maaş bağlayamaya bağlayamaya- like almak	converb_neg_plain_doubled	maaş bağlamaya bağlamaya- like almak	899	maaş bağlaya bağlaya	908	maaş bağlayabile bağlayabile
mazur görmek	converb_neg_abil_doubled	mazur göremeye göremeye- like almak	converb_neg_plain_doubled	mazur görmeye görmeye- like almak	899	mazur göre göre	908	mazur görebile görebile
meydan okumak	converb_neg_abil_doubled	meydan okuyamaya okuyamaya- like almak	converb_neg_plain_doubled	meydan okumaya okumaya- like almak	899	meydan okuya okuya	908	meydan okuyabile okuyabile
mürekkep yalamak	converb_neg_abil_doubled	mürekkep yalayamaya yalayamaya- like almak	converb_neg_plain_doubled	mürekkep yalamaya yalamaya- like almak	899	mürekkep yalaya yalaya	908	mürekkep yalayabile yalayabile
namaz kılmak	converb_neg_abil_doubled	namaz kılamaya kılamaya- like almak	converb_neg_plain_doubled	namaz kılmaya kılmaya- like almak	899	namaz kıla kıla	908	namaz kılabile kılabile
nefes aldırmak	converb_neg_abil_doubled	nefes aldıramaya aldıramaya- like almak	converb_neg_plain_doubled	nefes aldırmaya aldırmaya- like almak	899	nefes aldıra aldıra	908	nefes aldırabile aldırabile
nefes aldırtmak	converb_neg_abil_doubled	nefes aldırtamaya aldırtamaya- like almak	converb_neg_plain_doubled	nefes aldırtmaya aldırtmaya- like almak	899	nefes aldırta aldırta	908	nefes aldırtabile aldırtabile
ortadan kaldırmak	converb_neg_abil_doubled	ortadan kaldıramaya kaldıramaya- like almak	converb_neg_plain_doubled	ortadan kaldırmaya kaldırmaya- like almak	899	ortadan kaldıra kaldıra	908	ortadan kaldırabile kaldırabile
pireye kızıp yorgan yakmak	converb_neg_abil_doubled	pireye kızıp yorgan yakamaya yakamaya- like almak	converb_neg_plain_doubled	pireye kızıp yorgan yakmaya yakmaya- like almak	899	pireye kızıp yorgan yaka yaka	908	pireye kızıp yorgan yakabile yakabile
postu deldirmek	converb_neg_abil_doubled	postu deldiremeye deldiremeye- like almak	converb_neg_plain_doubled	postu deldirmeye deldirmeye- like almak	899	postu deldire deldire	908	postu deldirebile deldirebile
rüşvet almak	0	rüşvet alirim	899	rüşvet ala ala	908	rüşvet alabile alabile	917	rüşvet almaya almaya	926	rüşvet alamaya alamaya
ses kasmak	converb_neg_abil_doubled	ses kasamaya kasamaya- like almak	converb_neg_plain_doubled	ses kasmaya kasmaya- like almak	899	ses kasa kasa	908	ses kasabile kasabile
sigara içmek	converb_neg_abil_doubled	sigara içemeye içemeye- like almak	converb_neg_plain_doubled	sigara içmeye içmeye- like almak	899	sigara içe içe	908	sigara içebile içebile
sona ermek	converb_neg_abil_doubled	sona eremeye eremeye- like almak	converb_neg_plain_doubled	sona ermeye ermeye- like almak	899	sona ere ere	908	sona erebile erebile
tatmak	0	tadarım	24	tadıyorum	72	tadacağım	794	tadın
taş kesilmek	converb_neg_abil_doubled	taş kesilemeye kesilemeye- like almak	converb_neg_plain_doubled	taş kesilmeye kesilmeye- like almak	899	taş kesile kesile	908	taş kesilebile kesilebile
trollemek	24	trollüyorum
tuzağa düşmek	converb_neg_abil_doubled	tuzağa düşemeye düşemeye- like almak	converb_neg_plain_doubled	tuzağa düşmeye düşmeye- like almak	899	tuzağa düşe düşe	908	tuzağa düşebile düşebile
yaka silkmek	converb_neg_abil_doubled	yaka silkemeye silkemeye- like almak	converb_neg_plain_doubled	yaka silkmeye silkmeye- like almak	899	yaka silke silke	908	yaka silkebile silkebile
yiyip içmek	converb_neg_abil_doubled	yiyip içemeye içemeye- like almak	converb_neg_plain_doubled	yiyip içmeye içmeye- like almak	899	yiyip içe içe	908	yiyip içebile içebile
yüzüne gözüne bulaştırmak	converb_neg_abil_doubled	yüzüne gözüne bulaştıramaya bulaştıramaya- like almak	converb_neg_plain_doubled	yüzüne gözüne bulaştırmaya bulaştırmaya- like almak	899	yüzüne gözüne bulaştıra bulaştıra	908	yüzüne gözüne bulaştırabile bulaştırabile
yüzüne vurmak	converb_neg_abil_doubled	yüzüne vuramaya vuramaya- like almak	converb_neg_plain_doubled	yüzüne vurmaya vurmaya- like almak	899	yüzüne vura vura	908	yüzüne vurabile vurabile
zıbarıp yatmak	converb_neg_abil_doubled	zıbarıp yatamaya yatamaya- like almak	converb_neg_plain_doubled	zıbarıp yatmaya yatmaya- like almak	899	zıbarıp yata yata	908	zıbarıp yatabile yatabile
çarmıha germek	converb_neg_abil_doubled	çarmıha geremeye geremeye- like almak	converb_neg_plain_doubled	çarmıha germeye germeye- like almak	899	çarmıha gere gere	908	çarmıha gerebile gerebile
çocuk aldırmak	converb_neg_abil_doubled	çocuk aldıramaya aldıramaya- like almak	converb_neg_plain_doubled	çocuk aldırmaya aldırmaya- like almak	899	çocuk aldıra aldıra	908	çocuk aldırabile aldırabile
özür dilemek	converb_neg_abil_doubled	özür dileyemeye dileyemeye- like almak	converb_neg_plain_doubled	özür dilemeye dilemeye- like almak	899	özür dileye dileye	908	özür dileyebile dileyebile
ıslık çalmak	converb_neg_abil_doubled	ıslık çalamaya çalamaya- like almak	converb_neg_plain_doubled	ıslık çalmaya çalmaya- like almak	899	ıslık çala çala	908	ıslık çalabile çalabile
ığrıp çevirmek	converb_neg_abil_doubled	ığrıp çeviremeye çeviremeye- like almak	converb_neg_plain_doubled	ığrıp çevirmeye çevirmeye- like almak	899	ığrıp çevire çevire	908	ığrıp çevirebile çevirebile
"#,
    ),
};
