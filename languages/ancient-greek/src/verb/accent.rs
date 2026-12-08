//! Accent. Each word has a class: an accent pattern, which says cell by cell
//! which rule places the accent, and the syllable its stem is accented on,
//! counted from the lemma's end. `Stem`: where the lemma has it (persistent);
//! `Ending`: on the ending's first syllable; `Recessive`: as far from the end
//! as the law of limitation allows; `Last`, `NextToLast`: on that syllable of
//! the word. The law then moves it where it must, and
//! chooses acute or circumflex by the syllables' length.

use super::cell::*;
use flexion::{AccentPattern, Choice, StressClass};
use std::borrow::Cow;

/// Writes one accent pattern: the word it is named after, how many words
/// follow it, the pattern it is like (by its place, if any), then a row of
/// places per line, as the paradigm tables are laid out (`_`, or a row left
/// out: the place of the pattern it is like).
macro_rules! pattern {
    ($name:literal, $words:literal $(, like $parent:literal)?;
     $(ind_act_1: $c0:tt, $c1:tt, $c2:tt;)?
     $(ind_act_2: $c3:tt, $c4:tt, $c5:tt;)?
     $(ind_act_3: $c6:tt, $c7:tt, $c8:tt;)?
     $(ind_mid_1: $c9:tt, $c10:tt, $c11:tt;)?
     $(ind_mid_2: $c12:tt, $c13:tt, $c14:tt;)?
     $(ind_mid_3: $c15:tt, $c16:tt, $c17:tt;)?
     $(ind_pass_1: $c18:tt, $c19:tt, $c20:tt;)?
     $(ind_pass_2: $c21:tt, $c22:tt, $c23:tt;)?
     $(ind_pass_3: $c24:tt, $c25:tt, $c26:tt;)?
     $(subj_act_1: $c27:tt, $c28:tt, $c29:tt;)?
     $(subj_act_2: $c30:tt, $c31:tt, $c32:tt;)?
     $(subj_act_3: $c33:tt, $c34:tt, $c35:tt;)?
     $(subj_mid_1: $c36:tt, $c37:tt, $c38:tt;)?
     $(subj_mid_2: $c39:tt, $c40:tt, $c41:tt;)?
     $(subj_mid_3: $c42:tt, $c43:tt, $c44:tt;)?
     $(subj_pass_1: $c45:tt, $c46:tt, $c47:tt;)?
     $(subj_pass_2: $c48:tt, $c49:tt, $c50:tt;)?
     $(subj_pass_3: $c51:tt, $c52:tt, $c53:tt;)?
     $(opt_act_1: $c54:tt, $c55:tt, $c56:tt;)?
     $(opt_act_2: $c57:tt, $c58:tt, $c59:tt;)?
     $(opt_act_3: $c60:tt, $c61:tt, $c62:tt;)?
     $(opt_mid_1: $c63:tt, $c64:tt, $c65:tt;)?
     $(opt_mid_2: $c66:tt, $c67:tt, $c68:tt;)?
     $(opt_mid_3: $c69:tt, $c70:tt, $c71:tt;)?
     $(opt_pass_1: $c72:tt, $c73:tt, $c74:tt;)?
     $(opt_pass_2: $c75:tt, $c76:tt, $c77:tt;)?
     $(opt_pass_3: $c78:tt, $c79:tt, $c80:tt;)?
     $(present_imperative_act_2: $c81:tt, $c82:tt, $c83:tt;)?
     $(present_imperative_act_3: $c84:tt, $c85:tt, $c86:tt;)?
     $(present_imperative_mid_2: $c87:tt, $c88:tt, $c89:tt;)?
     $(present_imperative_mid_3: $c90:tt, $c91:tt, $c92:tt;)?
     $(present_imperative_pass_2: $c93:tt, $c94:tt, $c95:tt;)?
     $(present_imperative_pass_3: $c96:tt, $c97:tt, $c98:tt;)?
     $(imperfect_act_1: $c99:tt, $c100:tt, $c101:tt;)?
     $(imperfect_act_2: $c102:tt, $c103:tt, $c104:tt;)?
     $(imperfect_act_3: $c105:tt, $c106:tt, $c107:tt;)?
     $(imperfect_mid_1: $c108:tt, $c109:tt, $c110:tt;)?
     $(imperfect_mid_2: $c111:tt, $c112:tt, $c113:tt;)?
     $(imperfect_mid_3: $c114:tt, $c115:tt, $c116:tt;)?
     $(imperfect_pass_1: $c117:tt, $c118:tt, $c119:tt;)?
     $(imperfect_pass_2: $c120:tt, $c121:tt, $c122:tt;)?
     $(imperfect_pass_3: $c123:tt, $c124:tt, $c125:tt;)?
     $(future_ind_act_1: $c126:tt, $c127:tt, $c128:tt;)?
     $(future_ind_act_2: $c129:tt, $c130:tt, $c131:tt;)?
     $(future_ind_act_3: $c132:tt, $c133:tt, $c134:tt;)?
     $(future_ind_mid_1: $c135:tt, $c136:tt, $c137:tt;)?
     $(future_ind_mid_2: $c138:tt, $c139:tt, $c140:tt;)?
     $(future_ind_mid_3: $c141:tt, $c142:tt, $c143:tt;)?
     $(future_ind_pass_1: $c144:tt, $c145:tt, $c146:tt;)?
     $(future_ind_pass_2: $c147:tt, $c148:tt, $c149:tt;)?
     $(future_ind_pass_3: $c150:tt, $c151:tt, $c152:tt;)?
     $(future_opt_act_1: $c153:tt, $c154:tt, $c155:tt;)?
     $(future_opt_act_2: $c156:tt, $c157:tt, $c158:tt;)?
     $(future_opt_act_3: $c159:tt, $c160:tt, $c161:tt;)?
     $(future_opt_mid_1: $c162:tt, $c163:tt, $c164:tt;)?
     $(future_opt_mid_2: $c165:tt, $c166:tt, $c167:tt;)?
     $(future_opt_mid_3: $c168:tt, $c169:tt, $c170:tt;)?
     $(future_opt_pass_1: $c171:tt, $c172:tt, $c173:tt;)?
     $(future_opt_pass_2: $c174:tt, $c175:tt, $c176:tt;)?
     $(future_opt_pass_3: $c177:tt, $c178:tt, $c179:tt;)?
     $(aorist_ind_act_1: $c180:tt, $c181:tt, $c182:tt;)?
     $(aorist_ind_act_2: $c183:tt, $c184:tt, $c185:tt;)?
     $(aorist_ind_act_3: $c186:tt, $c187:tt, $c188:tt;)?
     $(aorist_ind_mid_1: $c189:tt, $c190:tt, $c191:tt;)?
     $(aorist_ind_mid_2: $c192:tt, $c193:tt, $c194:tt;)?
     $(aorist_ind_mid_3: $c195:tt, $c196:tt, $c197:tt;)?
     $(aorist_ind_pass_1: $c198:tt, $c199:tt, $c200:tt;)?
     $(aorist_ind_pass_2: $c201:tt, $c202:tt, $c203:tt;)?
     $(aorist_ind_pass_3: $c204:tt, $c205:tt, $c206:tt;)?
     $(aorist_subj_act_1: $c207:tt, $c208:tt, $c209:tt;)?
     $(aorist_subj_act_2: $c210:tt, $c211:tt, $c212:tt;)?
     $(aorist_subj_act_3: $c213:tt, $c214:tt, $c215:tt;)?
     $(aorist_subj_mid_1: $c216:tt, $c217:tt, $c218:tt;)?
     $(aorist_subj_mid_2: $c219:tt, $c220:tt, $c221:tt;)?
     $(aorist_subj_mid_3: $c222:tt, $c223:tt, $c224:tt;)?
     $(aorist_subj_pass_1: $c225:tt, $c226:tt, $c227:tt;)?
     $(aorist_subj_pass_2: $c228:tt, $c229:tt, $c230:tt;)?
     $(aorist_subj_pass_3: $c231:tt, $c232:tt, $c233:tt;)?
     $(aorist_opt_act_1: $c234:tt, $c235:tt, $c236:tt;)?
     $(aorist_opt_act_2: $c237:tt, $c238:tt, $c239:tt;)?
     $(aorist_opt_act_3: $c240:tt, $c241:tt, $c242:tt;)?
     $(aorist_opt_mid_1: $c243:tt, $c244:tt, $c245:tt;)?
     $(aorist_opt_mid_2: $c246:tt, $c247:tt, $c248:tt;)?
     $(aorist_opt_mid_3: $c249:tt, $c250:tt, $c251:tt;)?
     $(aorist_opt_pass_1: $c252:tt, $c253:tt, $c254:tt;)?
     $(aorist_opt_pass_2: $c255:tt, $c256:tt, $c257:tt;)?
     $(aorist_opt_pass_3: $c258:tt, $c259:tt, $c260:tt;)?
     $(aorist_imperative_act_2: $c261:tt, $c262:tt, $c263:tt;)?
     $(aorist_imperative_act_3: $c264:tt, $c265:tt, $c266:tt;)?
     $(aorist_imperative_mid_2: $c267:tt, $c268:tt, $c269:tt;)?
     $(aorist_imperative_mid_3: $c270:tt, $c271:tt, $c272:tt;)?
     $(aorist_imperative_pass_2: $c273:tt, $c274:tt, $c275:tt;)?
     $(aorist_imperative_pass_3: $c276:tt, $c277:tt, $c278:tt;)?
     $(perfect_ind_act_1: $c279:tt, $c280:tt, $c281:tt;)?
     $(perfect_ind_act_2: $c282:tt, $c283:tt, $c284:tt;)?
     $(perfect_ind_act_3: $c285:tt, $c286:tt, $c287:tt;)?
     $(perfect_ind_mid_1: $c288:tt, $c289:tt, $c290:tt;)?
     $(perfect_ind_mid_2: $c291:tt, $c292:tt, $c293:tt;)?
     $(perfect_ind_mid_3: $c294:tt, $c295:tt, $c296:tt;)?
     $(perfect_ind_pass_1: $c297:tt, $c298:tt, $c299:tt;)?
     $(perfect_ind_pass_2: $c300:tt, $c301:tt, $c302:tt;)?
     $(perfect_ind_pass_3: $c303:tt, $c304:tt, $c305:tt;)?
     $(perfect_subj_act_1: $c306:tt, $c307:tt, $c308:tt;)?
     $(perfect_subj_act_2: $c309:tt, $c310:tt, $c311:tt;)?
     $(perfect_subj_act_3: $c312:tt, $c313:tt, $c314:tt;)?
     $(perfect_subj_mid_1: $c315:tt, $c316:tt, $c317:tt;)?
     $(perfect_subj_mid_2: $c318:tt, $c319:tt, $c320:tt;)?
     $(perfect_subj_mid_3: $c321:tt, $c322:tt, $c323:tt;)?
     $(perfect_subj_pass_1: $c324:tt, $c325:tt, $c326:tt;)?
     $(perfect_subj_pass_2: $c327:tt, $c328:tt, $c329:tt;)?
     $(perfect_subj_pass_3: $c330:tt, $c331:tt, $c332:tt;)?
     $(perfect_opt_act_1: $c333:tt, $c334:tt, $c335:tt;)?
     $(perfect_opt_act_2: $c336:tt, $c337:tt, $c338:tt;)?
     $(perfect_opt_act_3: $c339:tt, $c340:tt, $c341:tt;)?
     $(perfect_opt_mid_1: $c342:tt, $c343:tt, $c344:tt;)?
     $(perfect_opt_mid_2: $c345:tt, $c346:tt, $c347:tt;)?
     $(perfect_opt_mid_3: $c348:tt, $c349:tt, $c350:tt;)?
     $(perfect_opt_pass_1: $c351:tt, $c352:tt, $c353:tt;)?
     $(perfect_opt_pass_2: $c354:tt, $c355:tt, $c356:tt;)?
     $(perfect_opt_pass_3: $c357:tt, $c358:tt, $c359:tt;)?
     $(perfect_imperative_act_2: $c360:tt, $c361:tt, $c362:tt;)?
     $(perfect_imperative_act_3: $c363:tt, $c364:tt, $c365:tt;)?
     $(perfect_imperative_mid_2: $c366:tt, $c367:tt, $c368:tt;)?
     $(perfect_imperative_mid_3: $c369:tt, $c370:tt, $c371:tt;)?
     $(perfect_imperative_pass_2: $c372:tt, $c373:tt, $c374:tt;)?
     $(perfect_imperative_pass_3: $c375:tt, $c376:tt, $c377:tt;)?
     $(pluperfect_act_1: $c378:tt, $c379:tt, $c380:tt;)?
     $(pluperfect_act_2: $c381:tt, $c382:tt, $c383:tt;)?
     $(pluperfect_act_3: $c384:tt, $c385:tt, $c386:tt;)?
     $(pluperfect_mid_1: $c387:tt, $c388:tt, $c389:tt;)?
     $(pluperfect_mid_2: $c390:tt, $c391:tt, $c392:tt;)?
     $(pluperfect_mid_3: $c393:tt, $c394:tt, $c395:tt;)?
     $(pluperfect_pass_1: $c396:tt, $c397:tt, $c398:tt;)?
     $(pluperfect_pass_2: $c399:tt, $c400:tt, $c401:tt;)?
     $(pluperfect_pass_3: $c402:tt, $c403:tt, $c404:tt;)?
     $(future_perfect_ind_act_1: $c405:tt, $c406:tt, $c407:tt;)?
     $(future_perfect_ind_act_2: $c408:tt, $c409:tt, $c410:tt;)?
     $(future_perfect_ind_act_3: $c411:tt, $c412:tt, $c413:tt;)?
     $(future_perfect_ind_mid_1: $c414:tt, $c415:tt, $c416:tt;)?
     $(future_perfect_ind_mid_2: $c417:tt, $c418:tt, $c419:tt;)?
     $(future_perfect_ind_mid_3: $c420:tt, $c421:tt, $c422:tt;)?
     $(future_perfect_ind_pass_1: $c423:tt, $c424:tt, $c425:tt;)?
     $(future_perfect_ind_pass_2: $c426:tt, $c427:tt, $c428:tt;)?
     $(future_perfect_ind_pass_3: $c429:tt, $c430:tt, $c431:tt;)?
     $(future_perfect_opt_act_1: $c432:tt, $c433:tt, $c434:tt;)?
     $(future_perfect_opt_act_2: $c435:tt, $c436:tt, $c437:tt;)?
     $(future_perfect_opt_act_3: $c438:tt, $c439:tt, $c440:tt;)?
     $(future_perfect_opt_mid_1: $c441:tt, $c442:tt, $c443:tt;)?
     $(future_perfect_opt_mid_2: $c444:tt, $c445:tt, $c446:tt;)?
     $(future_perfect_opt_mid_3: $c447:tt, $c448:tt, $c449:tt;)?
     $(future_perfect_opt_pass_1: $c450:tt, $c451:tt, $c452:tt;)?
     $(future_perfect_opt_pass_2: $c453:tt, $c454:tt, $c455:tt;)?
     $(future_perfect_opt_pass_3: $c456:tt, $c457:tt, $c458:tt;)?
     $(infinitive_pres: $c459:tt, $c460:tt, $c461:tt;)?
     $(infinitive_fut: $c462:tt, $c463:tt, $c464:tt;)?
     $(infinitive_aor: $c465:tt, $c466:tt, $c467:tt;)?
     $(infinitive_perf: $c468:tt, $c469:tt, $c470:tt;)?
     $(infinitive_futp: $c471:tt, $c472:tt, $c473:tt;)?
     $(participle_pres: $c474:tt, $c475:tt, $c476:tt;)?
     $(participle_fut: $c477:tt, $c478:tt, $c479:tt;)?
     $(participle_aor: $c480:tt, $c481:tt, $c482:tt;)?
     $(participle_perf: $c483:tt, $c484:tt, $c485:tt;)?
     $(participle_futp: $c486:tt, $c487:tt, $c488:tt;)?
    ) => {
        AccentPattern {
            name: Cow::Borrowed($name),
            words: $words,
            parent: like!($($parent)?),
            places: Cow::Borrowed(concat!(
                $(flexion::cell!($c0),)? "\t",
                $(flexion::cell!($c1),)? "\t",
                $(flexion::cell!($c2),)? "\t",
                $(flexion::cell!($c3),)? "\t",
                $(flexion::cell!($c4),)? "\t",
                $(flexion::cell!($c5),)? "\t",
                $(flexion::cell!($c6),)? "\t",
                $(flexion::cell!($c7),)? "\t",
                $(flexion::cell!($c8),)? "\t",
                $(flexion::cell!($c9),)? "\t",
                $(flexion::cell!($c10),)? "\t",
                $(flexion::cell!($c11),)? "\t",
                $(flexion::cell!($c12),)? "\t",
                $(flexion::cell!($c13),)? "\t",
                $(flexion::cell!($c14),)? "\t",
                $(flexion::cell!($c15),)? "\t",
                $(flexion::cell!($c16),)? "\t",
                $(flexion::cell!($c17),)? "\t",
                $(flexion::cell!($c18),)? "\t",
                $(flexion::cell!($c19),)? "\t",
                $(flexion::cell!($c20),)? "\t",
                $(flexion::cell!($c21),)? "\t",
                $(flexion::cell!($c22),)? "\t",
                $(flexion::cell!($c23),)? "\t",
                $(flexion::cell!($c24),)? "\t",
                $(flexion::cell!($c25),)? "\t",
                $(flexion::cell!($c26),)? "\t",
                $(flexion::cell!($c27),)? "\t",
                $(flexion::cell!($c28),)? "\t",
                $(flexion::cell!($c29),)? "\t",
                $(flexion::cell!($c30),)? "\t",
                $(flexion::cell!($c31),)? "\t",
                $(flexion::cell!($c32),)? "\t",
                $(flexion::cell!($c33),)? "\t",
                $(flexion::cell!($c34),)? "\t",
                $(flexion::cell!($c35),)? "\t",
                $(flexion::cell!($c36),)? "\t",
                $(flexion::cell!($c37),)? "\t",
                $(flexion::cell!($c38),)? "\t",
                $(flexion::cell!($c39),)? "\t",
                $(flexion::cell!($c40),)? "\t",
                $(flexion::cell!($c41),)? "\t",
                $(flexion::cell!($c42),)? "\t",
                $(flexion::cell!($c43),)? "\t",
                $(flexion::cell!($c44),)? "\t",
                $(flexion::cell!($c45),)? "\t",
                $(flexion::cell!($c46),)? "\t",
                $(flexion::cell!($c47),)? "\t",
                $(flexion::cell!($c48),)? "\t",
                $(flexion::cell!($c49),)? "\t",
                $(flexion::cell!($c50),)? "\t",
                $(flexion::cell!($c51),)? "\t",
                $(flexion::cell!($c52),)? "\t",
                $(flexion::cell!($c53),)? "\t",
                $(flexion::cell!($c54),)? "\t",
                $(flexion::cell!($c55),)? "\t",
                $(flexion::cell!($c56),)? "\t",
                $(flexion::cell!($c57),)? "\t",
                $(flexion::cell!($c58),)? "\t",
                $(flexion::cell!($c59),)? "\t",
                $(flexion::cell!($c60),)? "\t",
                $(flexion::cell!($c61),)? "\t",
                $(flexion::cell!($c62),)? "\t",
                $(flexion::cell!($c63),)? "\t",
                $(flexion::cell!($c64),)? "\t",
                $(flexion::cell!($c65),)? "\t",
                $(flexion::cell!($c66),)? "\t",
                $(flexion::cell!($c67),)? "\t",
                $(flexion::cell!($c68),)? "\t",
                $(flexion::cell!($c69),)? "\t",
                $(flexion::cell!($c70),)? "\t",
                $(flexion::cell!($c71),)? "\t",
                $(flexion::cell!($c72),)? "\t",
                $(flexion::cell!($c73),)? "\t",
                $(flexion::cell!($c74),)? "\t",
                $(flexion::cell!($c75),)? "\t",
                $(flexion::cell!($c76),)? "\t",
                $(flexion::cell!($c77),)? "\t",
                $(flexion::cell!($c78),)? "\t",
                $(flexion::cell!($c79),)? "\t",
                $(flexion::cell!($c80),)? "\t",
                $(flexion::cell!($c81),)? "\t",
                $(flexion::cell!($c82),)? "\t",
                $(flexion::cell!($c83),)? "\t",
                $(flexion::cell!($c84),)? "\t",
                $(flexion::cell!($c85),)? "\t",
                $(flexion::cell!($c86),)? "\t",
                $(flexion::cell!($c87),)? "\t",
                $(flexion::cell!($c88),)? "\t",
                $(flexion::cell!($c89),)? "\t",
                $(flexion::cell!($c90),)? "\t",
                $(flexion::cell!($c91),)? "\t",
                $(flexion::cell!($c92),)? "\t",
                $(flexion::cell!($c93),)? "\t",
                $(flexion::cell!($c94),)? "\t",
                $(flexion::cell!($c95),)? "\t",
                $(flexion::cell!($c96),)? "\t",
                $(flexion::cell!($c97),)? "\t",
                $(flexion::cell!($c98),)? "\t",
                $(flexion::cell!($c99),)? "\t",
                $(flexion::cell!($c100),)? "\t",
                $(flexion::cell!($c101),)? "\t",
                $(flexion::cell!($c102),)? "\t",
                $(flexion::cell!($c103),)? "\t",
                $(flexion::cell!($c104),)? "\t",
                $(flexion::cell!($c105),)? "\t",
                $(flexion::cell!($c106),)? "\t",
                $(flexion::cell!($c107),)? "\t",
                $(flexion::cell!($c108),)? "\t",
                $(flexion::cell!($c109),)? "\t",
                $(flexion::cell!($c110),)? "\t",
                $(flexion::cell!($c111),)? "\t",
                $(flexion::cell!($c112),)? "\t",
                $(flexion::cell!($c113),)? "\t",
                $(flexion::cell!($c114),)? "\t",
                $(flexion::cell!($c115),)? "\t",
                $(flexion::cell!($c116),)? "\t",
                $(flexion::cell!($c117),)? "\t",
                $(flexion::cell!($c118),)? "\t",
                $(flexion::cell!($c119),)? "\t",
                $(flexion::cell!($c120),)? "\t",
                $(flexion::cell!($c121),)? "\t",
                $(flexion::cell!($c122),)? "\t",
                $(flexion::cell!($c123),)? "\t",
                $(flexion::cell!($c124),)? "\t",
                $(flexion::cell!($c125),)? "\t",
                $(flexion::cell!($c126),)? "\t",
                $(flexion::cell!($c127),)? "\t",
                $(flexion::cell!($c128),)? "\t",
                $(flexion::cell!($c129),)? "\t",
                $(flexion::cell!($c130),)? "\t",
                $(flexion::cell!($c131),)? "\t",
                $(flexion::cell!($c132),)? "\t",
                $(flexion::cell!($c133),)? "\t",
                $(flexion::cell!($c134),)? "\t",
                $(flexion::cell!($c135),)? "\t",
                $(flexion::cell!($c136),)? "\t",
                $(flexion::cell!($c137),)? "\t",
                $(flexion::cell!($c138),)? "\t",
                $(flexion::cell!($c139),)? "\t",
                $(flexion::cell!($c140),)? "\t",
                $(flexion::cell!($c141),)? "\t",
                $(flexion::cell!($c142),)? "\t",
                $(flexion::cell!($c143),)? "\t",
                $(flexion::cell!($c144),)? "\t",
                $(flexion::cell!($c145),)? "\t",
                $(flexion::cell!($c146),)? "\t",
                $(flexion::cell!($c147),)? "\t",
                $(flexion::cell!($c148),)? "\t",
                $(flexion::cell!($c149),)? "\t",
                $(flexion::cell!($c150),)? "\t",
                $(flexion::cell!($c151),)? "\t",
                $(flexion::cell!($c152),)? "\t",
                $(flexion::cell!($c153),)? "\t",
                $(flexion::cell!($c154),)? "\t",
                $(flexion::cell!($c155),)? "\t",
                $(flexion::cell!($c156),)? "\t",
                $(flexion::cell!($c157),)? "\t",
                $(flexion::cell!($c158),)? "\t",
                $(flexion::cell!($c159),)? "\t",
                $(flexion::cell!($c160),)? "\t",
                $(flexion::cell!($c161),)? "\t",
                $(flexion::cell!($c162),)? "\t",
                $(flexion::cell!($c163),)? "\t",
                $(flexion::cell!($c164),)? "\t",
                $(flexion::cell!($c165),)? "\t",
                $(flexion::cell!($c166),)? "\t",
                $(flexion::cell!($c167),)? "\t",
                $(flexion::cell!($c168),)? "\t",
                $(flexion::cell!($c169),)? "\t",
                $(flexion::cell!($c170),)? "\t",
                $(flexion::cell!($c171),)? "\t",
                $(flexion::cell!($c172),)? "\t",
                $(flexion::cell!($c173),)? "\t",
                $(flexion::cell!($c174),)? "\t",
                $(flexion::cell!($c175),)? "\t",
                $(flexion::cell!($c176),)? "\t",
                $(flexion::cell!($c177),)? "\t",
                $(flexion::cell!($c178),)? "\t",
                $(flexion::cell!($c179),)? "\t",
                $(flexion::cell!($c180),)? "\t",
                $(flexion::cell!($c181),)? "\t",
                $(flexion::cell!($c182),)? "\t",
                $(flexion::cell!($c183),)? "\t",
                $(flexion::cell!($c184),)? "\t",
                $(flexion::cell!($c185),)? "\t",
                $(flexion::cell!($c186),)? "\t",
                $(flexion::cell!($c187),)? "\t",
                $(flexion::cell!($c188),)? "\t",
                $(flexion::cell!($c189),)? "\t",
                $(flexion::cell!($c190),)? "\t",
                $(flexion::cell!($c191),)? "\t",
                $(flexion::cell!($c192),)? "\t",
                $(flexion::cell!($c193),)? "\t",
                $(flexion::cell!($c194),)? "\t",
                $(flexion::cell!($c195),)? "\t",
                $(flexion::cell!($c196),)? "\t",
                $(flexion::cell!($c197),)? "\t",
                $(flexion::cell!($c198),)? "\t",
                $(flexion::cell!($c199),)? "\t",
                $(flexion::cell!($c200),)? "\t",
                $(flexion::cell!($c201),)? "\t",
                $(flexion::cell!($c202),)? "\t",
                $(flexion::cell!($c203),)? "\t",
                $(flexion::cell!($c204),)? "\t",
                $(flexion::cell!($c205),)? "\t",
                $(flexion::cell!($c206),)? "\t",
                $(flexion::cell!($c207),)? "\t",
                $(flexion::cell!($c208),)? "\t",
                $(flexion::cell!($c209),)? "\t",
                $(flexion::cell!($c210),)? "\t",
                $(flexion::cell!($c211),)? "\t",
                $(flexion::cell!($c212),)? "\t",
                $(flexion::cell!($c213),)? "\t",
                $(flexion::cell!($c214),)? "\t",
                $(flexion::cell!($c215),)? "\t",
                $(flexion::cell!($c216),)? "\t",
                $(flexion::cell!($c217),)? "\t",
                $(flexion::cell!($c218),)? "\t",
                $(flexion::cell!($c219),)? "\t",
                $(flexion::cell!($c220),)? "\t",
                $(flexion::cell!($c221),)? "\t",
                $(flexion::cell!($c222),)? "\t",
                $(flexion::cell!($c223),)? "\t",
                $(flexion::cell!($c224),)? "\t",
                $(flexion::cell!($c225),)? "\t",
                $(flexion::cell!($c226),)? "\t",
                $(flexion::cell!($c227),)? "\t",
                $(flexion::cell!($c228),)? "\t",
                $(flexion::cell!($c229),)? "\t",
                $(flexion::cell!($c230),)? "\t",
                $(flexion::cell!($c231),)? "\t",
                $(flexion::cell!($c232),)? "\t",
                $(flexion::cell!($c233),)? "\t",
                $(flexion::cell!($c234),)? "\t",
                $(flexion::cell!($c235),)? "\t",
                $(flexion::cell!($c236),)? "\t",
                $(flexion::cell!($c237),)? "\t",
                $(flexion::cell!($c238),)? "\t",
                $(flexion::cell!($c239),)? "\t",
                $(flexion::cell!($c240),)? "\t",
                $(flexion::cell!($c241),)? "\t",
                $(flexion::cell!($c242),)? "\t",
                $(flexion::cell!($c243),)? "\t",
                $(flexion::cell!($c244),)? "\t",
                $(flexion::cell!($c245),)? "\t",
                $(flexion::cell!($c246),)? "\t",
                $(flexion::cell!($c247),)? "\t",
                $(flexion::cell!($c248),)? "\t",
                $(flexion::cell!($c249),)? "\t",
                $(flexion::cell!($c250),)? "\t",
                $(flexion::cell!($c251),)? "\t",
                $(flexion::cell!($c252),)? "\t",
                $(flexion::cell!($c253),)? "\t",
                $(flexion::cell!($c254),)? "\t",
                $(flexion::cell!($c255),)? "\t",
                $(flexion::cell!($c256),)? "\t",
                $(flexion::cell!($c257),)? "\t",
                $(flexion::cell!($c258),)? "\t",
                $(flexion::cell!($c259),)? "\t",
                $(flexion::cell!($c260),)? "\t",
                $(flexion::cell!($c261),)? "\t",
                $(flexion::cell!($c262),)? "\t",
                $(flexion::cell!($c263),)? "\t",
                $(flexion::cell!($c264),)? "\t",
                $(flexion::cell!($c265),)? "\t",
                $(flexion::cell!($c266),)? "\t",
                $(flexion::cell!($c267),)? "\t",
                $(flexion::cell!($c268),)? "\t",
                $(flexion::cell!($c269),)? "\t",
                $(flexion::cell!($c270),)? "\t",
                $(flexion::cell!($c271),)? "\t",
                $(flexion::cell!($c272),)? "\t",
                $(flexion::cell!($c273),)? "\t",
                $(flexion::cell!($c274),)? "\t",
                $(flexion::cell!($c275),)? "\t",
                $(flexion::cell!($c276),)? "\t",
                $(flexion::cell!($c277),)? "\t",
                $(flexion::cell!($c278),)? "\t",
                $(flexion::cell!($c279),)? "\t",
                $(flexion::cell!($c280),)? "\t",
                $(flexion::cell!($c281),)? "\t",
                $(flexion::cell!($c282),)? "\t",
                $(flexion::cell!($c283),)? "\t",
                $(flexion::cell!($c284),)? "\t",
                $(flexion::cell!($c285),)? "\t",
                $(flexion::cell!($c286),)? "\t",
                $(flexion::cell!($c287),)? "\t",
                $(flexion::cell!($c288),)? "\t",
                $(flexion::cell!($c289),)? "\t",
                $(flexion::cell!($c290),)? "\t",
                $(flexion::cell!($c291),)? "\t",
                $(flexion::cell!($c292),)? "\t",
                $(flexion::cell!($c293),)? "\t",
                $(flexion::cell!($c294),)? "\t",
                $(flexion::cell!($c295),)? "\t",
                $(flexion::cell!($c296),)? "\t",
                $(flexion::cell!($c297),)? "\t",
                $(flexion::cell!($c298),)? "\t",
                $(flexion::cell!($c299),)? "\t",
                $(flexion::cell!($c300),)? "\t",
                $(flexion::cell!($c301),)? "\t",
                $(flexion::cell!($c302),)? "\t",
                $(flexion::cell!($c303),)? "\t",
                $(flexion::cell!($c304),)? "\t",
                $(flexion::cell!($c305),)? "\t",
                $(flexion::cell!($c306),)? "\t",
                $(flexion::cell!($c307),)? "\t",
                $(flexion::cell!($c308),)? "\t",
                $(flexion::cell!($c309),)? "\t",
                $(flexion::cell!($c310),)? "\t",
                $(flexion::cell!($c311),)? "\t",
                $(flexion::cell!($c312),)? "\t",
                $(flexion::cell!($c313),)? "\t",
                $(flexion::cell!($c314),)? "\t",
                $(flexion::cell!($c315),)? "\t",
                $(flexion::cell!($c316),)? "\t",
                $(flexion::cell!($c317),)? "\t",
                $(flexion::cell!($c318),)? "\t",
                $(flexion::cell!($c319),)? "\t",
                $(flexion::cell!($c320),)? "\t",
                $(flexion::cell!($c321),)? "\t",
                $(flexion::cell!($c322),)? "\t",
                $(flexion::cell!($c323),)? "\t",
                $(flexion::cell!($c324),)? "\t",
                $(flexion::cell!($c325),)? "\t",
                $(flexion::cell!($c326),)? "\t",
                $(flexion::cell!($c327),)? "\t",
                $(flexion::cell!($c328),)? "\t",
                $(flexion::cell!($c329),)? "\t",
                $(flexion::cell!($c330),)? "\t",
                $(flexion::cell!($c331),)? "\t",
                $(flexion::cell!($c332),)? "\t",
                $(flexion::cell!($c333),)? "\t",
                $(flexion::cell!($c334),)? "\t",
                $(flexion::cell!($c335),)? "\t",
                $(flexion::cell!($c336),)? "\t",
                $(flexion::cell!($c337),)? "\t",
                $(flexion::cell!($c338),)? "\t",
                $(flexion::cell!($c339),)? "\t",
                $(flexion::cell!($c340),)? "\t",
                $(flexion::cell!($c341),)? "\t",
                $(flexion::cell!($c342),)? "\t",
                $(flexion::cell!($c343),)? "\t",
                $(flexion::cell!($c344),)? "\t",
                $(flexion::cell!($c345),)? "\t",
                $(flexion::cell!($c346),)? "\t",
                $(flexion::cell!($c347),)? "\t",
                $(flexion::cell!($c348),)? "\t",
                $(flexion::cell!($c349),)? "\t",
                $(flexion::cell!($c350),)? "\t",
                $(flexion::cell!($c351),)? "\t",
                $(flexion::cell!($c352),)? "\t",
                $(flexion::cell!($c353),)? "\t",
                $(flexion::cell!($c354),)? "\t",
                $(flexion::cell!($c355),)? "\t",
                $(flexion::cell!($c356),)? "\t",
                $(flexion::cell!($c357),)? "\t",
                $(flexion::cell!($c358),)? "\t",
                $(flexion::cell!($c359),)? "\t",
                $(flexion::cell!($c360),)? "\t",
                $(flexion::cell!($c361),)? "\t",
                $(flexion::cell!($c362),)? "\t",
                $(flexion::cell!($c363),)? "\t",
                $(flexion::cell!($c364),)? "\t",
                $(flexion::cell!($c365),)? "\t",
                $(flexion::cell!($c366),)? "\t",
                $(flexion::cell!($c367),)? "\t",
                $(flexion::cell!($c368),)? "\t",
                $(flexion::cell!($c369),)? "\t",
                $(flexion::cell!($c370),)? "\t",
                $(flexion::cell!($c371),)? "\t",
                $(flexion::cell!($c372),)? "\t",
                $(flexion::cell!($c373),)? "\t",
                $(flexion::cell!($c374),)? "\t",
                $(flexion::cell!($c375),)? "\t",
                $(flexion::cell!($c376),)? "\t",
                $(flexion::cell!($c377),)? "\t",
                $(flexion::cell!($c378),)? "\t",
                $(flexion::cell!($c379),)? "\t",
                $(flexion::cell!($c380),)? "\t",
                $(flexion::cell!($c381),)? "\t",
                $(flexion::cell!($c382),)? "\t",
                $(flexion::cell!($c383),)? "\t",
                $(flexion::cell!($c384),)? "\t",
                $(flexion::cell!($c385),)? "\t",
                $(flexion::cell!($c386),)? "\t",
                $(flexion::cell!($c387),)? "\t",
                $(flexion::cell!($c388),)? "\t",
                $(flexion::cell!($c389),)? "\t",
                $(flexion::cell!($c390),)? "\t",
                $(flexion::cell!($c391),)? "\t",
                $(flexion::cell!($c392),)? "\t",
                $(flexion::cell!($c393),)? "\t",
                $(flexion::cell!($c394),)? "\t",
                $(flexion::cell!($c395),)? "\t",
                $(flexion::cell!($c396),)? "\t",
                $(flexion::cell!($c397),)? "\t",
                $(flexion::cell!($c398),)? "\t",
                $(flexion::cell!($c399),)? "\t",
                $(flexion::cell!($c400),)? "\t",
                $(flexion::cell!($c401),)? "\t",
                $(flexion::cell!($c402),)? "\t",
                $(flexion::cell!($c403),)? "\t",
                $(flexion::cell!($c404),)? "\t",
                $(flexion::cell!($c405),)? "\t",
                $(flexion::cell!($c406),)? "\t",
                $(flexion::cell!($c407),)? "\t",
                $(flexion::cell!($c408),)? "\t",
                $(flexion::cell!($c409),)? "\t",
                $(flexion::cell!($c410),)? "\t",
                $(flexion::cell!($c411),)? "\t",
                $(flexion::cell!($c412),)? "\t",
                $(flexion::cell!($c413),)? "\t",
                $(flexion::cell!($c414),)? "\t",
                $(flexion::cell!($c415),)? "\t",
                $(flexion::cell!($c416),)? "\t",
                $(flexion::cell!($c417),)? "\t",
                $(flexion::cell!($c418),)? "\t",
                $(flexion::cell!($c419),)? "\t",
                $(flexion::cell!($c420),)? "\t",
                $(flexion::cell!($c421),)? "\t",
                $(flexion::cell!($c422),)? "\t",
                $(flexion::cell!($c423),)? "\t",
                $(flexion::cell!($c424),)? "\t",
                $(flexion::cell!($c425),)? "\t",
                $(flexion::cell!($c426),)? "\t",
                $(flexion::cell!($c427),)? "\t",
                $(flexion::cell!($c428),)? "\t",
                $(flexion::cell!($c429),)? "\t",
                $(flexion::cell!($c430),)? "\t",
                $(flexion::cell!($c431),)? "\t",
                $(flexion::cell!($c432),)? "\t",
                $(flexion::cell!($c433),)? "\t",
                $(flexion::cell!($c434),)? "\t",
                $(flexion::cell!($c435),)? "\t",
                $(flexion::cell!($c436),)? "\t",
                $(flexion::cell!($c437),)? "\t",
                $(flexion::cell!($c438),)? "\t",
                $(flexion::cell!($c439),)? "\t",
                $(flexion::cell!($c440),)? "\t",
                $(flexion::cell!($c441),)? "\t",
                $(flexion::cell!($c442),)? "\t",
                $(flexion::cell!($c443),)? "\t",
                $(flexion::cell!($c444),)? "\t",
                $(flexion::cell!($c445),)? "\t",
                $(flexion::cell!($c446),)? "\t",
                $(flexion::cell!($c447),)? "\t",
                $(flexion::cell!($c448),)? "\t",
                $(flexion::cell!($c449),)? "\t",
                $(flexion::cell!($c450),)? "\t",
                $(flexion::cell!($c451),)? "\t",
                $(flexion::cell!($c452),)? "\t",
                $(flexion::cell!($c453),)? "\t",
                $(flexion::cell!($c454),)? "\t",
                $(flexion::cell!($c455),)? "\t",
                $(flexion::cell!($c456),)? "\t",
                $(flexion::cell!($c457),)? "\t",
                $(flexion::cell!($c458),)? "\t",
                $(flexion::cell!($c459),)? "\t",
                $(flexion::cell!($c460),)? "\t",
                $(flexion::cell!($c461),)? "\t",
                $(flexion::cell!($c462),)? "\t",
                $(flexion::cell!($c463),)? "\t",
                $(flexion::cell!($c464),)? "\t",
                $(flexion::cell!($c465),)? "\t",
                $(flexion::cell!($c466),)? "\t",
                $(flexion::cell!($c467),)? "\t",
                $(flexion::cell!($c468),)? "\t",
                $(flexion::cell!($c469),)? "\t",
                $(flexion::cell!($c470),)? "\t",
                $(flexion::cell!($c471),)? "\t",
                $(flexion::cell!($c472),)? "\t",
                $(flexion::cell!($c473),)? "\t",
                $(flexion::cell!($c474),)? "\t",
                $(flexion::cell!($c475),)? "\t",
                $(flexion::cell!($c476),)? "\t",
                $(flexion::cell!($c477),)? "\t",
                $(flexion::cell!($c478),)? "\t",
                $(flexion::cell!($c479),)? "\t",
                $(flexion::cell!($c480),)? "\t",
                $(flexion::cell!($c481),)? "\t",
                $(flexion::cell!($c482),)? "\t",
                $(flexion::cell!($c483),)? "\t",
                $(flexion::cell!($c484),)? "\t",
                $(flexion::cell!($c485),)? "\t",
                $(flexion::cell!($c486),)? "\t",
                $(flexion::cell!($c487),)? "\t",
                $(flexion::cell!($c488),)? "\t",
            )),
        }
    };
}

/// The pattern an accent pattern is like, by its place.
macro_rules! like {
    () => {
        None
    };
    ($parent:literal) => {
        Some($parent)
    };
}

/// The accent patterns, commonest first.
pub static PATTERNS: [AccentPattern<'static>; 32] = [
    // 0, `ἐχω`: 989 words.
    pattern!("ἐχω", 989;
    ind_act_1: Stem, Stem, Stem;
    ind_act_2: Stem, Stem, Stem;
    ind_act_3: Stem, Stem, Stem;
    ind_mid_1: Stem, Stem, Recessive;
    ind_mid_2: Stem, Stem, Stem;
    ind_mid_3: Stem, Stem, Stem;
    ind_pass_1: Stem, Stem, Recessive;
    ind_pass_2: Stem, Stem, Stem;
    ind_pass_3: Stem, Stem, Stem;
    subj_act_1: Stem, Stem, Stem;
    subj_act_2: Stem, Stem, Stem;
    subj_act_3: Stem, Stem, Stem;
    subj_mid_1: Stem, Stem, Recessive;
    subj_mid_2: Stem, Stem, Stem;
    subj_mid_3: Stem, Stem, Stem;
    subj_pass_1: Stem, Stem, Recessive;
    subj_pass_2: Stem, Stem, Stem;
    subj_pass_3: Stem, Stem, Stem;
    opt_act_1: Recessive, Stem, Stem;
    opt_act_2: Recessive, Stem, Stem;
    opt_act_3: Recessive, Recessive, Stem;
    opt_mid_1: Recessive, Stem, Recessive;
    opt_mid_2: Stem, Stem, Stem;
    opt_mid_3: Stem, Recessive, Stem;
    opt_pass_1: Recessive, Stem, Recessive;
    opt_pass_2: Stem, Stem, Stem;
    opt_pass_3: Stem, Recessive, Stem;
    present_imperative_act_2: Recessive, Stem, Stem;
    present_imperative_act_3: Recessive, Recessive, NextToLast;
    present_imperative_mid_2: Stem, Stem, Stem;
    present_imperative_mid_3: Recessive, Recessive, Recessive;
    present_imperative_pass_2: Stem, Stem, Stem;
    present_imperative_pass_3: Recessive, Recessive, NextToLast;
    imperfect_act_1: Recessive, Stem, Stem;
    imperfect_act_2: Recessive, Stem, Stem;
    imperfect_act_3: Recessive, Stem, Recessive;
    imperfect_mid_1: Recessive, Stem, Recessive;
    imperfect_mid_2: Stem, Stem, Stem;
    imperfect_mid_3: Stem, Recessive, Stem;
    imperfect_pass_1: Recessive, Stem, Recessive;
    imperfect_pass_2: Stem, Stem, Stem;
    imperfect_pass_3: Stem, Recessive, Stem;
    future_ind_act_1: Recessive, Stem, Recessive;
    future_ind_act_2: Recessive, Recessive, Recessive;
    future_ind_act_3: Recessive, Recessive, Recessive;
    future_ind_mid_1: Recessive, Stem, Recessive;
    future_ind_mid_2: Recessive, Recessive, Recessive;
    future_ind_mid_3: Recessive, Recessive, Recessive;
    future_ind_pass_1: Recessive, Stem, Recessive;
    future_ind_pass_2: Recessive, Recessive, Recessive;
    future_ind_pass_3: Recessive, Recessive, Recessive;
    future_opt_act_1: Recessive, Stem, Recessive;
    future_opt_act_2: Recessive, Recessive, Recessive;
    future_opt_act_3: Recessive, Recessive, Recessive;
    future_opt_mid_1: Recessive, Stem, Recessive;
    future_opt_mid_2: Recessive, Recessive, Recessive;
    future_opt_mid_3: Recessive, Recessive, Recessive;
    future_opt_pass_1: Recessive, Stem, Recessive;
    future_opt_pass_2: Recessive, Recessive, Recessive;
    future_opt_pass_3: Recessive, Recessive, Recessive;
    aorist_ind_act_1: Recessive, Stem, Recessive;
    aorist_ind_act_2: Recessive, Recessive, Recessive;
    aorist_ind_act_3: Recessive, Recessive, Recessive;
    aorist_ind_mid_1: Recessive, Stem, Recessive;
    aorist_ind_mid_2: Recessive, Recessive, Recessive;
    aorist_ind_mid_3: Recessive, Recessive, Recessive;
    aorist_ind_pass_1: Recessive, Stem, Recessive;
    aorist_ind_pass_2: Recessive, Recessive, Recessive;
    aorist_ind_pass_3: Recessive, Recessive, Recessive;
    aorist_subj_act_1: Recessive, Stem, Recessive;
    aorist_subj_act_2: Recessive, Recessive, Recessive;
    aorist_subj_act_3: Recessive, Recessive, Recessive;
    aorist_subj_mid_1: Recessive, Stem, Recessive;
    aorist_subj_mid_2: Recessive, Recessive, Recessive;
    aorist_subj_mid_3: Recessive, Recessive, Recessive;
    aorist_subj_pass_1: Last, Stem, NextToLast;
    aorist_subj_pass_2: Last, NextToLast, NextToLast;
    aorist_subj_pass_3: Last, NextToLast, NextToLast;
    aorist_opt_act_1: Recessive, Stem, Recessive;
    aorist_opt_act_2: Recessive, Recessive, Recessive;
    aorist_opt_act_3: Recessive, Recessive, Recessive;
    aorist_opt_mid_1: Recessive, Stem, Recessive;
    aorist_opt_mid_2: Recessive, Recessive, Recessive;
    aorist_opt_mid_3: Recessive, Recessive, Recessive;
    aorist_opt_pass_1: Recessive, Stem, NextToLast;
    aorist_opt_pass_2: Recessive, NextToLast, NextToLast;
    aorist_opt_pass_3: Recessive, Recessive, NextToLast;
    aorist_imperative_act_2: Recessive, Recessive, Recessive;
    aorist_imperative_act_3: Recessive, Recessive, Recessive;
    aorist_imperative_mid_2: Recessive, Recessive, Recessive;
    aorist_imperative_mid_3: Recessive, Recessive, Recessive;
    aorist_imperative_pass_2: Recessive, Recessive, Recessive;
    aorist_imperative_pass_3: Recessive, Recessive, Recessive;
    perfect_ind_act_1: Recessive, Stem, Recessive;
    perfect_ind_act_2: Recessive, Recessive, Recessive;
    perfect_ind_act_3: Recessive, Recessive, Recessive;
    perfect_ind_mid_1: Recessive, Stem, Recessive;
    perfect_ind_mid_2: Recessive, Recessive, Recessive;
    perfect_ind_mid_3: Recessive, Recessive, Recessive;
    perfect_ind_pass_1: Recessive, Stem, Recessive;
    perfect_ind_pass_2: Recessive, Recessive, Recessive;
    perfect_ind_pass_3: Recessive, Recessive, Recessive;
    perfect_subj_act_1: Recessive, Stem, Recessive;
    perfect_subj_act_2: Recessive, Recessive, Recessive;
    perfect_subj_act_3: Recessive, Recessive, Recessive;
    perfect_subj_mid_1: NextToLast, Stem, NextToLast;
    perfect_subj_mid_2: NextToLast, NextToLast, NextToLast;
    perfect_subj_mid_3: NextToLast, NextToLast, NextToLast;
    perfect_subj_pass_1: NextToLast, Stem, NextToLast;
    perfect_subj_pass_2: NextToLast, NextToLast, NextToLast;
    perfect_subj_pass_3: NextToLast, NextToLast, NextToLast;
    perfect_opt_act_1: Recessive, Stem, Recessive;
    perfect_opt_act_2: Recessive, Recessive, Recessive;
    perfect_opt_act_3: Recessive, Stem, Recessive;
    perfect_opt_mid_1: NextToLast, Stem, NextToLast;
    perfect_opt_mid_2: NextToLast, NextToLast, NextToLast;
    perfect_opt_mid_3: NextToLast, NextToLast, NextToLast;
    perfect_opt_pass_1: NextToLast, Stem, NextToLast;
    perfect_opt_pass_2: NextToLast, NextToLast, NextToLast;
    perfect_opt_pass_3: NextToLast, NextToLast, NextToLast;
    perfect_imperative_act_2: Recessive, Recessive, Recessive;
    perfect_imperative_act_3: Stem, Stem, NextToLast;
    perfect_imperative_mid_2: Recessive, Recessive, Recessive;
    perfect_imperative_mid_3: Recessive, Recessive, Recessive;
    perfect_imperative_pass_2: Recessive, Recessive, Recessive;
    perfect_imperative_pass_3: Recessive, Recessive, Recessive;
    pluperfect_act_1: Recessive, Stem, Recessive;
    pluperfect_act_2: Recessive, Recessive, Recessive;
    pluperfect_act_3: Recessive, Stem, Recessive;
    pluperfect_mid_1: Recessive, Stem, Recessive;
    pluperfect_mid_2: Recessive, Recessive, Recessive;
    pluperfect_mid_3: Recessive, Recessive, Recessive;
    pluperfect_pass_1: Recessive, Stem, Recessive;
    pluperfect_pass_2: Recessive, Recessive, Recessive;
    pluperfect_pass_3: Recessive, Recessive, Recessive;
    future_perfect_ind_act_1: Stem, Stem, Stem;
    future_perfect_ind_act_2: Stem, Stem, Stem;
    future_perfect_ind_act_3: Stem, Stem, Stem;
    future_perfect_ind_mid_1: Stem, Stem, Stem;
    future_perfect_ind_mid_2: Stem, Stem, Stem;
    future_perfect_ind_mid_3: Stem, Stem, Stem;
    future_perfect_ind_pass_1: Stem, Stem, Stem;
    future_perfect_ind_pass_2: Stem, Stem, Stem;
    future_perfect_ind_pass_3: Stem, Stem, Stem;
    future_perfect_opt_act_1: Stem, Stem, Stem;
    future_perfect_opt_act_2: Stem, Stem, Stem;
    future_perfect_opt_act_3: Stem, Stem, Stem;
    future_perfect_opt_mid_1: Stem, Stem, Stem;
    future_perfect_opt_mid_2: Stem, Stem, Stem;
    future_perfect_opt_mid_3: Stem, Stem, Stem;
    future_perfect_opt_pass_1: Stem, Stem, Stem;
    future_perfect_opt_pass_2: Stem, Stem, Stem;
    future_perfect_opt_pass_3: Stem, Stem, Stem;
    infinitive_pres: Stem, Stem, Stem;
    infinitive_fut: Recessive, Recessive, Recessive;
    infinitive_aor: NextToLast, Stem, NextToLast;
    infinitive_perf: NextToLast, NextToLast, NextToLast;
    infinitive_futp: Stem, Stem, Stem;
    participle_pres: Stem, Recessive, Recessive;
    participle_fut: NextToLast, Recessive, Recessive;
    participle_aor: Stem, Recessive, Last;
    participle_perf: Last, NextToLast, NextToLast;
    participle_futp: Stem, Stem, Stem;
    ),
    // 1, `ποιεω`: 290 words. Like 0 (`ἐχω`), except in 13 cells.
    pattern!("ποιεω", 290, like 0;
    imperfect_act_1: _, _, Ending;
    imperfect_act_2: _, Ending, Ending;
    imperfect_mid_2: Ending, Ending, Ending;
    imperfect_mid_3: Ending, _, Ending;
    imperfect_pass_2: Ending, Ending, Ending;
    imperfect_pass_3: Ending, _, Ending;
    ),
    // 2, `ἀξῐοω`: 248 words. Like 1 (`ποιεω`), except in 70 cells.
    pattern!("ἀξῐοω", 248, like 1;
    ind_act_1: Ending, _, Ending;
    ind_act_2: Ending, Ending, Ending;
    ind_act_3: Ending, Ending, Ending;
    ind_mid_1: Ending, _, _;
    ind_mid_2: Ending, Ending, Ending;
    ind_mid_3: Ending, Ending, Ending;
    ind_pass_1: Ending, _, _;
    ind_pass_2: Ending, Ending, Ending;
    ind_pass_3: Ending, Ending, Ending;
    subj_act_1: Ending, _, Ending;
    subj_act_2: Ending, Ending, Ending;
    subj_act_3: Ending, Ending, Ending;
    subj_mid_1: Ending, _, _;
    subj_mid_2: Ending, Ending, Ending;
    subj_mid_3: Ending, Ending, Ending;
    subj_pass_1: Ending, _, _;
    subj_pass_2: Ending, Ending, Ending;
    subj_pass_3: Ending, Ending, Ending;
    opt_act_1: _, _, Ending;
    opt_act_2: _, Ending, Ending;
    opt_act_3: _, _, Ending;
    opt_mid_2: Ending, Ending, Ending;
    opt_mid_3: Ending, _, Ending;
    opt_pass_2: Ending, Ending, Ending;
    opt_pass_3: Ending, _, Ending;
    present_imperative_act_2: _, Ending, Ending;
    present_imperative_mid_2: Ending, Ending, Ending;
    present_imperative_pass_2: Ending, Ending, Ending;
    infinitive_pres: Ending, Ending, Ending;
    participle_pres: Ending, _, _;
    ),
    // 3, `καθιζω`: 175 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("καθιζω", 175, like 0;
    future_ind_act_1: Ending, _, Ending;
    future_ind_act_2: Ending, Ending, Ending;
    future_ind_act_3: Ending, Ending, Ending;
    future_ind_mid_1: Ending, _, _;
    future_ind_mid_2: Ending, Ending, Ending;
    future_ind_mid_3: Ending, Ending, Ending;
    future_opt_act_1: _, _, Ending;
    future_opt_act_2: _, Ending, Ending;
    future_opt_act_3: _, _, Ending;
    future_opt_mid_2: Ending, Ending, Ending;
    future_opt_mid_3: Ending, _, Ending;
    infinitive_fut: Ending, Ending, _;
    participle_fut: Ending, _, _;
    ),
    // 4, `ὁρῐζω`: 83 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("ὁρῐζω", 83, like 0;
    future_ind_act_1: Last, _, NextToLast;
    future_ind_act_2: Last, NextToLast, NextToLast;
    future_ind_act_3: Last, NextToLast, NextToLast;
    future_ind_mid_1: NextToLast, _, _;
    future_ind_mid_2: Last, NextToLast, NextToLast;
    future_ind_mid_3: NextToLast, NextToLast, NextToLast;
    future_opt_act_1: _, _, NextToLast;
    future_opt_act_2: _, NextToLast, NextToLast;
    future_opt_act_3: _, _, NextToLast;
    future_opt_mid_2: NextToLast, NextToLast, NextToLast;
    future_opt_mid_3: NextToLast, _, NextToLast;
    infinitive_fut: Last, NextToLast, _;
    participle_fut: Last, _, _;
    ),
    // 5, `ἀνᾰγω`: 48 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("ἀνᾰγω", 48, like 0;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: Last, NextToLast, _;
    participle_aor: Last, _, _;
    ),
    // 6, `ἀνῐστημῐ`: 30 words. Like 0 (`ἐχω`), except in 29 cells.
    pattern!("ἀνῐστημῐ", 30, like 0;
    ind_act_3: _, _, Ending;
    subj_act_1: Ending, _, Ending;
    subj_act_2: Ending, Ending, Ending;
    subj_act_3: Ending, Ending, Ending;
    subj_mid_1: Ending, _, _;
    subj_mid_2: Ending, Ending, Ending;
    subj_mid_3: Ending, Ending, Ending;
    subj_pass_1: Ending, _, _;
    subj_pass_2: Ending, Ending, Ending;
    subj_pass_3: Ending, Ending, Ending;
    opt_act_1: _, _, Ending;
    opt_act_2: _, Ending, Ending;
    opt_act_3: _, _, Ending;
    infinitive_pres: NextToLast, _, _;
    participle_pres: Ending, _, _;
    ),
    // 7, `ζωννῡμῐ`: 23 words. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("ζωννῡμῐ", 23, like 0;
    infinitive_pres: NextToLast, _, _;
    participle_pres: Ending, _, _;
    ),
    // 8, `τῐθημῐ`: 22 words. Like 6 (`ἀνῐστημῐ`), except in 11 cells.
    pattern!("τῐθημῐ", 22, like 6;
    ind_act_3: _, _, Stem;
    opt_mid_2: Ending, Ending, Ending;
    opt_mid_3: Ending, _, Ending;
    opt_pass_2: Ending, Ending, Ending;
    opt_pass_3: Ending, _, Ending;
    ),
    // 9, `προσᾰγω`: 19 words. Like 0 (`ἐχω`), except in 6 cells.
    pattern!("προσᾰγω", 19, like 0;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    infinitive_aor: Last, _, _;
    participle_aor: Last, _, _;
    ),
    // 10, `ἀναιρεω`: 17 words. Like 9 (`προσᾰγω`), except in 85 cells.
    pattern!("ἀναιρεω", 17, like 9;
    ind_act_1: Last, _, NextToLast;
    ind_act_2: Last, NextToLast, NextToLast;
    ind_act_3: Last, NextToLast, NextToLast;
    ind_mid_1: NextToLast, _, _;
    ind_mid_2: Last, NextToLast, NextToLast;
    ind_mid_3: NextToLast, NextToLast, NextToLast;
    ind_pass_1: NextToLast, _, _;
    ind_pass_2: Last, NextToLast, NextToLast;
    ind_pass_3: NextToLast, NextToLast, NextToLast;
    subj_act_1: Last, _, NextToLast;
    subj_act_2: Last, NextToLast, NextToLast;
    subj_act_3: Last, NextToLast, NextToLast;
    subj_mid_1: NextToLast, _, _;
    subj_mid_2: Last, NextToLast, NextToLast;
    subj_mid_3: NextToLast, NextToLast, NextToLast;
    subj_pass_1: NextToLast, _, _;
    subj_pass_2: Last, NextToLast, NextToLast;
    subj_pass_3: NextToLast, NextToLast, NextToLast;
    opt_act_1: _, _, NextToLast;
    opt_act_2: _, NextToLast, NextToLast;
    opt_act_3: _, _, NextToLast;
    opt_mid_2: NextToLast, NextToLast, NextToLast;
    opt_mid_3: NextToLast, _, NextToLast;
    opt_pass_2: NextToLast, NextToLast, NextToLast;
    opt_pass_3: NextToLast, _, NextToLast;
    present_imperative_act_2: _, NextToLast, NextToLast;
    present_imperative_mid_2: Last, NextToLast, NextToLast;
    present_imperative_pass_2: Last, NextToLast, NextToLast;
    imperfect_act_1: _, _, NextToLast;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: Last, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, NextToLast;
    imperfect_pass_2: Last, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, NextToLast;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_pres: Last, NextToLast, NextToLast;
    infinitive_aor: _, NextToLast, _;
    participle_pres: Last, _, _;
    ),
    // 11, `ἀφῑημῐ`: 13 words. Like 9 (`προσᾰγω`), except in 6 cells.
    pattern!("ἀφῑημῐ", 13, like 9;
    imperfect_act_1: NextToLast, _, _;
    imperfect_act_2: NextToLast, _, _;
    imperfect_act_3: NextToLast, _, NextToLast;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: _, NextToLast, _;
    ),
    // 12, `φευγω`: 12 words. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("φευγω", 12, like 0;
    infinitive_aor: Ending, _, _;
    participle_aor: Ending, _, _;
    ),
    // 13, `ἐνῑημῐ`: 11 words. Like 7 (`ζωννῡμῐ`), except in 1 cell.
    pattern!("ἐνῑημῐ", 11, like 7;
    participle_pres: Last, _, _;
    ),
    // 14, `ἀρᾰρῐσκω`: 10 words. Like 2 (`ἀξῐοω`), except in 29 cells.
    pattern!("ἀρᾰρῐσκω", 10, like 2;
    ind_act_1: Stem, _, _;
    ind_act_2: Stem, _, _;
    ind_act_3: Stem, _, _;
    ind_mid_2: Stem, _, _;
    ind_pass_2: Stem, _, _;
    subj_act_1: Stem, _, _;
    subj_act_2: Stem, _, _;
    subj_act_3: Stem, _, _;
    subj_mid_2: Stem, _, _;
    subj_pass_2: Stem, _, _;
    present_imperative_mid_2: Stem, _, _;
    present_imperative_pass_2: Stem, _, _;
    imperfect_act_1: _, _, Stem;
    imperfect_act_2: _, Stem, Stem;
    imperfect_mid_2: Stem, Stem, Stem;
    imperfect_mid_3: Stem, _, Stem;
    imperfect_pass_2: Stem, Stem, Stem;
    imperfect_pass_3: Stem, _, Stem;
    infinitive_pres: Stem, _, _;
    infinitive_aor: _, Recessive, _;
    participle_pres: Stem, _, _;
    participle_aor: Recessive, _, _;
    ),
    // 15, `μῐμνησκω`: 8 words. Like 0 (`ἐχω`), except in 5 cells.
    pattern!("μῐμνησκω", 8, like 0;
    aorist_subj_pass_1: Stem, _, _;
    aorist_subj_pass_2: Stem, _, _;
    aorist_subj_pass_3: Stem, _, _;
    infinitive_aor: _, Recessive, _;
    participle_aor: Recessive, _, _;
    ),
    // 16, `εἰδον`: 8 words. Like 9 (`προσᾰγω`), except in 3 cells.
    pattern!("εἰδον", 8, like 9;
    aorist_imperative_act_2: Last, _, _;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: _, NextToLast, _;
    ),
    // 17, `ἐνδεω`: 7 words. Like 0 (`ἐχω`), except in 11 cells.
    pattern!("ἐνδεω", 7, like 0;
    imperfect_act_1: _, _, NextToLast;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: _, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, NextToLast;
    imperfect_pass_2: _, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, NextToLast;
    ),
    // 18, `ὑπᾰρχω`: 7 words. Like 0 (`ἐχω`), except in 8 cells.
    pattern!("ὑπᾰρχω", 7, like 0;
    imperfect_act_1: Stem, _, _;
    imperfect_act_2: Stem, _, _;
    imperfect_act_3: Stem, _, Stem;
    aorist_ind_act_1: Stem, _, _;
    aorist_ind_act_2: Stem, _, _;
    aorist_ind_act_3: Stem, _, Stem;
    ),
    // 19, `ἀπειπον`: 6 words. Like 4 (`ὁρῐζω`), except in 8 cells.
    pattern!("ἀπειπον", 6, like 4;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: Last, NextToLast, _;
    participle_aor: Last, _, _;
    ),
    // 20, `μετειμι`: 6 words. Like 13 (`ἐνῑημῐ`), except in 5 cells.
    pattern!("μετειμι", 6, like 13;
    imperfect_act_1: NextToLast, _, Ending;
    imperfect_act_2: _, Ending, Ending;
    imperfect_act_3: _, _, NextToLast;
    ),
    // 21, `τελεω`: 6 words. Like 2 (`ἀξῐοω`), except in 27 cells.
    pattern!("τελεω", 6, like 2;
    future_ind_act_1: Ending, _, Ending;
    future_ind_act_2: Ending, Ending, Ending;
    future_ind_act_3: Ending, Ending, Ending;
    future_ind_mid_1: Ending, _, _;
    future_ind_mid_2: Ending, Ending, Ending;
    future_ind_mid_3: Ending, Ending, Ending;
    future_opt_act_1: _, _, Ending;
    future_opt_act_2: _, Ending, Ending;
    future_opt_act_3: _, _, Ending;
    future_opt_mid_2: Ending, Ending, Ending;
    future_opt_mid_3: Ending, _, Ending;
    infinitive_fut: Ending, Ending, _;
    participle_fut: Ending, _, _;
    ),
    // 22, `προωθεω`: 6 words. Like 2 (`ἀξῐοω`), except in 13 cells.
    pattern!("προωθεω", 6, like 2;
    imperfect_act_1: _, _, NextToLast;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: Stem, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, NextToLast;
    imperfect_pass_2: Stem, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, NextToLast;
    ),
    // 23, `κᾰτᾰβαινω`: 5 words. Like 0 (`ἐχω`), except in 12 cells.
    pattern!("κᾰτᾰβαινω", 5, like 0;
    aorist_subj_act_1: Stem, _, Stem;
    aorist_subj_act_2: Stem, Stem, Stem;
    aorist_subj_act_3: Stem, Stem, Stem;
    aorist_opt_act_1: _, _, Stem;
    aorist_opt_act_2: _, Stem, Stem;
    aorist_opt_act_3: _, _, Stem;
    ),
    // 24, `χεω`: 5 words. Like 17 (`ἐνδεω`), except in 4 cells.
    pattern!("χεω", 5, like 17;
    present_imperative_act_2: Stem, _, _;
    imperfect_act_1: _, _, Stem;
    imperfect_mid_3: _, _, Stem;
    imperfect_pass_3: _, _, Stem;
    ),
    // 25, `προβαλλω`: 4 words. Like 3 (`καθιζω`), except in 4 cells.
    pattern!("προβαλλω", 4, like 3;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: Ending, Ending, _;
    participle_aor: Ending, _, _;
    ),
    // 26, `λᾰμβᾰνω`: 4 words. Like 15 (`μῐμνησκω`), except in 5 cells.
    pattern!("λᾰμβᾰνω", 4, like 15;
    aorist_imperative_act_2: Stem, _, _;
    aorist_imperative_mid_2: Stem, _, _;
    infinitive_aor: Stem, Stem, _;
    participle_aor: Stem, _, _;
    ),
    // 27, `ὀμνῡμῐ`: 4 words. Like 3 (`καθιζω`), except in 2 cells.
    pattern!("ὀμνῡμῐ", 4, like 3;
    infinitive_pres: NextToLast, _, _;
    participle_pres: Ending, _, _;
    ),
    // 28, `προϊσχω`: 3 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("προϊσχω", 3, like 0;
    imperfect_act_1: Stem, _, _;
    imperfect_act_2: Stem, _, _;
    imperfect_act_3: Stem, _, Stem;
    ),
    // 29, `ἐνδῠω`: 2 words. Like 22 (`προωθεω`), except in 11 cells.
    pattern!("ἐνδῠω", 2, like 22;
    imperfect_act_1: _, _, Stem;
    imperfect_act_2: _, Stem, Stem;
    imperfect_mid_2: _, Stem, Stem;
    imperfect_mid_3: Stem, _, Stem;
    imperfect_pass_2: _, Stem, Stem;
    imperfect_pass_3: Stem, _, Stem;
    ),
    // 30, `δᾰμαζω`: 2 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("δᾰμαζω", 2, like 0;
    future_ind_act_1: Stem, _, Stem;
    future_ind_act_2: Stem, Stem, Stem;
    future_ind_act_3: Stem, Stem, Stem;
    future_ind_mid_1: Stem, _, _;
    future_ind_mid_2: Stem, Stem, Stem;
    future_ind_mid_3: Stem, Stem, Stem;
    future_opt_act_1: _, _, Stem;
    future_opt_act_2: _, Stem, Stem;
    future_opt_act_3: _, _, Stem;
    future_opt_mid_2: Stem, Stem, Stem;
    future_opt_mid_3: Stem, _, Stem;
    infinitive_fut: Stem, Stem, _;
    participle_fut: Stem, _, _;
    ),
    // 31, `περθω`: 1 word. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("περθω", 1, like 0;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: _, Ending, _;
    ),
];

/// Every accent class: a pattern and the stem's accented syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentClass {
    /// Pattern `ἐχω`, the stem accented on its next-to-last: 811 words.
    Ἐχω,
    /// Pattern `ποιεω`, the stem accented on its next-to-last: 274 words.
    Ποιεω,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 3 from the end: 210 words.
    Ἀξῐοω,
    /// Pattern `ἐχω`, the stem accented on its syllable 3 from the end: 168 words.
    Σῠνᾰγω,
    /// Pattern `καθιζω`, the stem accented on its next-to-last: 165 words.
    Καθιζω,
    /// Pattern `ὁρῐζω`, the stem accented on its next-to-last: 56 words.
    Ὁρῐζω,
    /// Pattern `ἀνῐστημῐ`, the stem accented on its syllable 3 from the end: 30 words.
    Ἀνῐστημῐ,
    /// Pattern `ὁρῐζω`, the stem accented on its syllable 3 from the end: 25 words.
    Ἀνατρεχω,
    /// Pattern `ἀνᾰγω`, the stem accented on its syllable 3 from the end: 23 words.
    Ἀνᾰγω,
    /// Pattern `ἀνᾰγω`, the stem accented on its next-to-last: 22 words.
    Στειχω,
    /// Pattern `ζωννῡμῐ`, the stem accented on its syllable 3 from the end: 22 words.
    Ζωννῡμῐ,
    /// Pattern `τῐθημῐ`, the stem accented on its syllable 3 from the end: 22 words.
    Τῐθημῐ,
    /// Pattern `ἀξῐοω`, never on the stem: 18 words.
    Προσερχομαι,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 4 from the end: 15 words.
    Ἡγεομαι,
    /// Pattern `ποιεω`, the stem accented on its syllable 3 from the end: 13 words.
    Χρᾰομαι,
    /// Pattern `προσᾰγω`, the stem accented on its syllable 4 from the end: 13 words.
    Πᾰρερχομαι,
    /// Pattern `καθιζω`, the stem accented on its syllable 3 from the end: 10 words.
    Λογῐζομαι,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 4 from the end: 10 words.
    Ἀναιρεω,
    /// Pattern `ἐνῑημῐ`, the stem accented on its syllable 3 from the end: 10 words.
    Ῥηγνῡμῐ,
    /// Pattern `ἀφῑημῐ`, the stem accented on its syllable 3 from the end: 9 words.
    Πᾰρεχω,
    /// Pattern `φευγω`, the stem accented on its syllable 3 from the end: 7 words.
    Ἀνᾰβλᾰστᾰνω,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on the lemma's last syllable: 7 words.
    Γῡροω,
    /// Pattern `μῐμνησκω`, the stem accented on its next-to-last: 7 words.
    Μῐμνησκω,
    /// Pattern `μετειμι`, the stem accented on its syllable 3 from the end: 6 words.
    Μετειμι,
    /// Pattern `ἐχω`, the stem accented on its syllable 4 from the end: 5 words.
    Θεᾰομαι,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 3 from the end: 5 words.
    Περῐοραω,
    /// Pattern `φευγω`, the stem accented on its next-to-last: 5 words.
    Φευγω,
    /// Pattern `ἐνδεω`, the stem accented on its next-to-last: 5 words.
    Ἐνδεω,
    /// Pattern `ὑπᾰρχω`, the stem accented on its next-to-last: 5 words.
    Ὑπᾰρχω,
    /// Pattern `χεω`, the stem accented on its next-to-last: 5 words.
    Χεω,
    /// Pattern `ἐχω`, the stem accented on the lemma's last syllable: 4 words.
    Δει,
    /// Pattern `ἀξῐοω`, the stem accented on its next-to-last: 4 words.
    Εἰμῐ,
    /// Pattern `προσᾰγω`, the stem accented on its next-to-last: 4 words.
    Ἐξευρῐσκω,
    /// Pattern `ἀφῑημῐ`, the stem accented on its syllable 4 from the end: 4 words.
    Ἀφῑημῐ,
    /// Pattern `εἰδον`, the stem accented on its next-to-last: 4 words.
    Εἰδον,
    /// Pattern `ἀπειπον`, the stem accented on its syllable 3 from the end: 4 words.
    Ἀπειπον,
    /// Pattern `προωθεω`, the stem accented on its syllable 3 from the end: 4 words.
    Προωθεω,
    /// Pattern `προβαλλω`, the stem accented on its next-to-last: 4 words.
    Προβαλλω,
    /// Pattern `λᾰμβᾰνω`, the stem accented on its next-to-last: 4 words.
    Λᾰμβᾰνω,
    /// Pattern `ὀμνῡμῐ`, the stem accented on its syllable 3 from the end: 4 words.
    Ὀμνῡμῐ,
    /// Pattern `ἀνᾰγω`, the stem accented on its syllable 4 from the end: 3 words.
    Ἀνιημῐ,
    /// Pattern `εἰδον`, never on the stem: 3 words.
    Προειπον,
    /// Pattern `τελεω`, the stem accented on its next-to-last: 3 words.
    Τελεω,
    /// Pattern `τελεω`, the stem accented on its syllable 3 from the end: 3 words.
    Πᾰρᾰκᾰλεω,
    /// Pattern `κᾰτᾰβαινω`, the stem accented on its next-to-last: 3 words.
    Κᾰτᾰβαινω,
    /// Pattern `προϊσχω`, the stem accented on its next-to-last: 3 words.
    Προϊσχω,
    /// Pattern `ὁρῐζω`, the stem accented on its syllable 4 from the end: 2 words.
    Ἀγωνιζομαι,
    /// Pattern `προσᾰγω`, the stem accented on its syllable 3 from the end: 2 words.
    Προσᾰγω,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on its syllable 3 from the end: 2 words.
    Ἀρᾰρῐσκω,
    /// Pattern `ὑπᾰρχω`, the stem accented on its syllable 3 from the end: 2 words.
    Ἐπορνῡμῐ,
    /// Pattern `ἀπειπον`, the stem accented on its next-to-last: 2 words.
    Ἀντιλεγω,
    /// Pattern `κᾰτᾰβαινω`, the stem accented on its syllable 3 from the end: 2 words.
    Κᾰθῑημῐ,
    /// Pattern `ἐνδῠω`, the stem accented on the lemma's last syllable: 2 words.
    Ἐνδῠω,
    /// Pattern `δᾰμαζω`, the stem accented on its next-to-last: 2 words.
    Δᾰμαζω,
    /// Pattern `ἐχω`, never on the stem: 1 word.
    Περνημῐ,
    /// Pattern `ποιεω`, never on the stem: 1 word.
    Ἀλαομαι,
    /// Pattern `ποιεω`, the stem accented on the lemma's last syllable: 1 word.
    Ζω,
    /// Pattern `ποιεω`, the stem accented on its syllable 4 from the end: 1 word.
    Μωμᾰομαι,
    /// Pattern `ἀξῐοω`, the stem accented on the lemma's last syllable: 1 word.
    Ῥαινω,
    /// Pattern `ζωννῡμῐ`, the stem accented on its next-to-last: 1 word.
    Κῐω,
    /// Pattern `ἀναιρεω`, the stem accented on its next-to-last: 1 word.
    Διπλοω,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 5 from the end: 1 word.
    Ἐξικνεομαι,
    /// Pattern `ἐνῑημῐ`, the stem accented on its syllable 4 from the end: 1 word.
    Ἐνῑημῐ,
    /// Pattern `ἀρᾰρῐσκω`, never on the stem: 1 word.
    Ὠχρῐω,
    /// Pattern `μῐμνησκω`, the stem accented on its syllable 3 from the end: 1 word.
    Ἐπιμιμνησκομαι,
    /// Pattern `εἰδον`, the stem accented on its syllable 3 from the end: 1 word.
    Ἀπολᾰμβᾰνω,
    /// Pattern `ἐνδεω`, the stem accented on the lemma's last syllable: 1 word.
    Μειδᾰω,
    /// Pattern `ἐνδεω`, the stem accented on its syllable 3 from the end: 1 word.
    Δεξῐοομαι,
    /// Pattern `προωθεω`, the stem accented on its next-to-last: 1 word.
    Δρᾱω,
    /// Pattern `προωθεω`, the stem accented on its syllable 4 from the end: 1 word.
    Μῡκᾰομαι,
    /// Pattern `περθω`, the stem accented on its next-to-last: 1 word.
    Περθω,
}

impl AccentClass {
    /// Every class, in order.
    pub const ALL: [AccentClass; 71] = [
        AccentClass::Ἐχω,
        AccentClass::Ποιεω,
        AccentClass::Ἀξῐοω,
        AccentClass::Σῠνᾰγω,
        AccentClass::Καθιζω,
        AccentClass::Ὁρῐζω,
        AccentClass::Ἀνῐστημῐ,
        AccentClass::Ἀνατρεχω,
        AccentClass::Ἀνᾰγω,
        AccentClass::Στειχω,
        AccentClass::Ζωννῡμῐ,
        AccentClass::Τῐθημῐ,
        AccentClass::Προσερχομαι,
        AccentClass::Ἡγεομαι,
        AccentClass::Χρᾰομαι,
        AccentClass::Πᾰρερχομαι,
        AccentClass::Λογῐζομαι,
        AccentClass::Ἀναιρεω,
        AccentClass::Ῥηγνῡμῐ,
        AccentClass::Πᾰρεχω,
        AccentClass::Ἀνᾰβλᾰστᾰνω,
        AccentClass::Γῡροω,
        AccentClass::Μῐμνησκω,
        AccentClass::Μετειμι,
        AccentClass::Θεᾰομαι,
        AccentClass::Περῐοραω,
        AccentClass::Φευγω,
        AccentClass::Ἐνδεω,
        AccentClass::Ὑπᾰρχω,
        AccentClass::Χεω,
        AccentClass::Δει,
        AccentClass::Εἰμῐ,
        AccentClass::Ἐξευρῐσκω,
        AccentClass::Ἀφῑημῐ,
        AccentClass::Εἰδον,
        AccentClass::Ἀπειπον,
        AccentClass::Προωθεω,
        AccentClass::Προβαλλω,
        AccentClass::Λᾰμβᾰνω,
        AccentClass::Ὀμνῡμῐ,
        AccentClass::Ἀνιημῐ,
        AccentClass::Προειπον,
        AccentClass::Τελεω,
        AccentClass::Πᾰρᾰκᾰλεω,
        AccentClass::Κᾰτᾰβαινω,
        AccentClass::Προϊσχω,
        AccentClass::Ἀγωνιζομαι,
        AccentClass::Προσᾰγω,
        AccentClass::Ἀρᾰρῐσκω,
        AccentClass::Ἐπορνῡμῐ,
        AccentClass::Ἀντιλεγω,
        AccentClass::Κᾰθῑημῐ,
        AccentClass::Ἐνδῠω,
        AccentClass::Δᾰμαζω,
        AccentClass::Περνημῐ,
        AccentClass::Ἀλαομαι,
        AccentClass::Ζω,
        AccentClass::Μωμᾰομαι,
        AccentClass::Ῥαινω,
        AccentClass::Κῐω,
        AccentClass::Διπλοω,
        AccentClass::Ἐξικνεομαι,
        AccentClass::Ἐνῑημῐ,
        AccentClass::Ὠχρῐω,
        AccentClass::Ἐπιμιμνησκομαι,
        AccentClass::Ἀπολᾰμβᾰνω,
        AccentClass::Μειδᾰω,
        AccentClass::Δεξῐοομαι,
        AccentClass::Δρᾱω,
        AccentClass::Μῡκᾰομαι,
        AccentClass::Περθω,
    ];
}

impl flexion::Label for AccentClass {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

/// The classes' patterns and stem syllables.
pub static CLASSES: [StressClass<'static>; 71] = [
    StressClass {
        name: Cow::Borrowed("ἐχω"),
        pattern: 0, // ἐχω
        vowel: Some(1),
        words: 811,
    },
    StressClass {
        name: Cow::Borrowed("ποιεω"),
        pattern: 1, // ποιεω
        vowel: Some(1),
        words: 274,
    },
    StressClass {
        name: Cow::Borrowed("ἀξῐοω"),
        pattern: 2, // ἀξῐοω
        vowel: Some(2),
        words: 210,
    },
    StressClass {
        name: Cow::Borrowed("σῠνᾰγω"),
        pattern: 0, // ἐχω
        vowel: Some(2),
        words: 168,
    },
    StressClass {
        name: Cow::Borrowed("καθιζω"),
        pattern: 3, // καθιζω
        vowel: Some(1),
        words: 165,
    },
    StressClass {
        name: Cow::Borrowed("ὁρῐζω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(1),
        words: 56,
    },
    StressClass {
        name: Cow::Borrowed("ἀνῐστημῐ"),
        pattern: 6, // ἀνῐστημῐ
        vowel: Some(2),
        words: 30,
    },
    StressClass {
        name: Cow::Borrowed("ἀνατρεχω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(2),
        words: 25,
    },
    StressClass {
        name: Cow::Borrowed("ἀνᾰγω"),
        pattern: 5, // ἀνᾰγω
        vowel: Some(2),
        words: 23,
    },
    StressClass {
        name: Cow::Borrowed("στειχω"),
        pattern: 5, // ἀνᾰγω
        vowel: Some(1),
        words: 22,
    },
    StressClass {
        name: Cow::Borrowed("ζωννῡμῐ"),
        pattern: 7, // ζωννῡμῐ
        vowel: Some(2),
        words: 22,
    },
    StressClass {
        name: Cow::Borrowed("τῐθημῐ"),
        pattern: 8, // τῐθημῐ
        vowel: Some(2),
        words: 22,
    },
    StressClass {
        name: Cow::Borrowed("προσερχομαι"),
        pattern: 2, // ἀξῐοω
        vowel: None,
        words: 18,
    },
    StressClass {
        name: Cow::Borrowed("ἡγεομαι"),
        pattern: 2, // ἀξῐοω
        vowel: Some(3),
        words: 15,
    },
    StressClass {
        name: Cow::Borrowed("χρᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(2),
        words: 13,
    },
    StressClass {
        name: Cow::Borrowed("πᾰρερχομαι"),
        pattern: 9, // προσᾰγω
        vowel: Some(3),
        words: 13,
    },
    StressClass {
        name: Cow::Borrowed("λογῐζομαι"),
        pattern: 3, // καθιζω
        vowel: Some(2),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("ἀναιρεω"),
        pattern: 10, // ἀναιρεω
        vowel: Some(3),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("ῥηγνῡμῐ"),
        pattern: 13, // ἐνῑημῐ
        vowel: Some(2),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("πᾰρεχω"),
        pattern: 11, // ἀφῑημῐ
        vowel: Some(2),
        words: 9,
    },
    StressClass {
        name: Cow::Borrowed("ἀνᾰβλᾰστᾰνω"),
        pattern: 12, // φευγω
        vowel: Some(2),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("γῡροω"),
        pattern: 14, // ἀρᾰρῐσκω
        vowel: Some(0),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("μῐμνησκω"),
        pattern: 15, // μῐμνησκω
        vowel: Some(1),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("μετειμι"),
        pattern: 20, // μετειμι
        vowel: Some(2),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("θεᾰομαι"),
        pattern: 0, // ἐχω
        vowel: Some(3),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("περῐοραω"),
        pattern: 10, // ἀναιρεω
        vowel: Some(2),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("φευγω"),
        pattern: 12, // φευγω
        vowel: Some(1),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("ἐνδεω"),
        pattern: 17, // ἐνδεω
        vowel: Some(1),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("ὑπᾰρχω"),
        pattern: 18, // ὑπᾰρχω
        vowel: Some(1),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("χεω"),
        pattern: 24, // χεω
        vowel: Some(1),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("δει"),
        pattern: 0, // ἐχω
        vowel: Some(0),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("εἰμῐ"),
        pattern: 2, // ἀξῐοω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἐξευρῐσκω"),
        pattern: 9, // προσᾰγω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἀφῑημῐ"),
        pattern: 11, // ἀφῑημῐ
        vowel: Some(3),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("εἰδον"),
        pattern: 16, // εἰδον
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἀπειπον"),
        pattern: 19, // ἀπειπον
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("προωθεω"),
        pattern: 22, // προωθεω
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("προβαλλω"),
        pattern: 25, // προβαλλω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("λᾰμβᾰνω"),
        pattern: 26, // λᾰμβᾰνω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ὀμνῡμῐ"),
        pattern: 27, // ὀμνῡμῐ
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἀνιημῐ"),
        pattern: 5, // ἀνᾰγω
        vowel: Some(3),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("προειπον"),
        pattern: 16, // εἰδον
        vowel: None,
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("τελεω"),
        pattern: 21, // τελεω
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("πᾰρᾰκᾰλεω"),
        pattern: 21, // τελεω
        vowel: Some(2),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("κᾰτᾰβαινω"),
        pattern: 23, // κᾰτᾰβαινω
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("προϊσχω"),
        pattern: 28, // προϊσχω
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ἀγωνιζομαι"),
        pattern: 4, // ὁρῐζω
        vowel: Some(3),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("προσᾰγω"),
        pattern: 9, // προσᾰγω
        vowel: Some(2),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἀρᾰρῐσκω"),
        pattern: 14, // ἀρᾰρῐσκω
        vowel: Some(2),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἐπορνῡμῐ"),
        pattern: 18, // ὑπᾰρχω
        vowel: Some(2),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἀντιλεγω"),
        pattern: 19, // ἀπειπον
        vowel: Some(1),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("κᾰθῑημῐ"),
        pattern: 23, // κᾰτᾰβαινω
        vowel: Some(2),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἐνδῠω"),
        pattern: 29, // ἐνδῠω
        vowel: Some(0),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("δᾰμαζω"),
        pattern: 30, // δᾰμαζω
        vowel: Some(1),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("περνημῐ"),
        pattern: 0, // ἐχω
        vowel: None,
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἀλαομαι"),
        pattern: 1, // ποιεω
        vowel: None,
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ζω"),
        pattern: 1, // ποιεω
        vowel: Some(0),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μωμᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ῥαινω"),
        pattern: 2, // ἀξῐοω
        vowel: Some(0),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("κῐω"),
        pattern: 7, // ζωννῡμῐ
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("διπλοω"),
        pattern: 10, // ἀναιρεω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἐξικνεομαι"),
        pattern: 10, // ἀναιρεω
        vowel: Some(4),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἐνῑημῐ"),
        pattern: 13, // ἐνῑημῐ
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ὠχρῐω"),
        pattern: 14, // ἀρᾰρῐσκω
        vowel: None,
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἐπιμιμνησκομαι"),
        pattern: 15, // μῐμνησκω
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἀπολᾰμβᾰνω"),
        pattern: 16, // εἰδον
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μειδᾰω"),
        pattern: 17, // ἐνδεω
        vowel: Some(0),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("δεξῐοομαι"),
        pattern: 17, // ἐνδεω
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("δρᾱω"),
        pattern: 22, // προωθεω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μῡκᾰομαι"),
        pattern: 22, // προωθεω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("περθω"),
        pattern: 31, // περθω
        vowel: Some(1),
        words: 1,
    },
];

use AccentClass::*;

/// Which class a word is of: 66 rules and 1,262 listed words.
pub const CLASS: Choice<'static, AccentClass> = flexion::choice! {
    rules {
        "" => [Ἐχω 811, Ποιεω 274, Ἀξῐοω 210, Σῠνᾰγω 168, Καθιζω 165, Ὁρῐζω 56, Ἀνῐστημῐ 30, Ἀνατρεχω 25, Ἀνᾰγω 23, Στειχω 22, Ζωννῡμῐ 22, Τῐθημῐ 22, Προσερχομαι 18, Ἡγεομαι 15, Χρᾰομαι 13, Πᾰρερχομαι 13, Λογῐζομαι 10, Ἀναιρεω 10, Ῥηγνῡμῐ 10, Πᾰρεχω 9, Ἀνᾰβλᾰστᾰνω 7, Γῡροω 7, Μῐμνησκω 7, Μετειμι 6, Θεᾰομαι 5, Περῐοραω 5, Φευγω 5, Ἐνδεω 5, Ὑπᾰρχω 5, Χεω 5, Δει 4, Εἰμῐ 4, Ἐξευρῐσκω 4, Ἀφῑημῐ 4, Εἰδον 4, Ἀπειπον 4, Προωθεω 4, Προβαλλω 4, Λᾰμβᾰνω 4, Ὀμνῡμῐ 4, Ἀνιημῐ 3, Προειπον 3, Τελεω 3, Πᾰρᾰκᾰλεω 3, Κᾰτᾰβαινω 3, Προϊσχω 3, Ἀγωνιζομαι 2, Προσᾰγω 2, Ἀρᾰρῐσκω 2, Ἐπορνῡμῐ 2, Ἀντιλεγω 2, Κᾰθῑημῐ 2, Ἐνδῠω 2, Δᾰμαζω 2, Περνημῐ 1, Ἀλαομαι 1, Ζω 1, Μωμᾰομαι 1, Ῥαινω 1, Κῐω 1, Διπλοω 1, Ἐξικνεομαι 1, Ἐνῑημῐ 1, Ὠχρῐω 1, Ἐπιμιμνησκομαι 1, Ἀπολᾰμβᾰνω 1, Μειδᾰω 1, Δεξῐοομαι 1, Δρᾱω 1, Μῡκᾰομαι 1, Περθω 1],
        "α" => [Ῥηγνῡμῐ 2, Ἐχω 1, Θεᾰομαι 1],
        "ε" => [Σῠνᾰγω 5],
        "ι" => [Σῠνᾰγω 111, Ἀνῐστημῐ 30, Ζωννῡμῐ 22, Τῐθημῐ 22, Προσερχομαι 16, Ἡγεομαι 15, Πᾰρερχομαι 13, Χρᾰομαι 12, Ἐχω 10, Λογῐζομαι 10, Ἀνατρεχω 9, Ῥηγνῡμῐ 8, Ἀνᾰγω 7, Μετειμι 6, Ἀφῑημῐ 4, Ὀμνῡμῐ 4, Θεᾰομαι 3, Ἀνιημῐ 3, Ἀναιρεω 2, Ἀνᾰβλᾰστᾰνω 2, Εἰμῐ 2, Ἀγωνιζομαι 2, Ἐπορνῡμῐ 2, Κᾰθῑημῐ 2, Ἀξῐοω 1, Στειχω 1, Δει 1, Προσᾰγω 1, Ἀρᾰρῐσκω 1, Περνημῐ 1, Ἀλαομαι 1, Μωμᾰομαι 1, Ἐξικνεομαι 1, Ἐνῑημῐ 1, Ἐπιμιμνησκομαι 1, Δεξῐοομαι 1, Μῡκᾰομαι 1],
        "αι" => [Σῠνᾰγω 104, Προσερχομαι 16, Ἡγεομαι 15, Χρᾰομαι 12, Πᾰρερχομαι 11, Λογῐζομαι 10, Ἀνατρεχω 8, Ἀνᾰγω 7, Ἀνῐστημῐ 6, Ἐχω 5, Τῐθημῐ 5, Θεᾰομαι 3, Ἀναιρεω 2, Ἀνᾰβλᾰστᾰνω 2, Ἀνιημῐ 2, Ἀγωνιζομαι 2, Στειχω 1, Ἀρᾰρῐσκω 1, Κᾰθῑημῐ 1, Ἀλαομαι 1, Μωμᾰομαι 1, Ἐξικνεομαι 1, Ἐπιμιμνησκομαι 1, Δεξῐοομαι 1, Μῡκᾰομαι 1],
        "αμαι" => [Ἀνῐστημῐ 6, Σῠνᾰγω 1],
        "ιμαι" => [Τῐθημῐ 4, Ἐχω 1, Σῠνᾰγω 1],
        "δομαι" => [Σῠνᾰγω 10],
        "εομαι" => [Ἡγεομαι 10, Προσερχομαι 6, Χρᾰομαι 5, Σῠνᾰγω 3, Ἀναιρεω 2, Ἀρᾰρῐσκω 1, Ἐξικνεομαι 1],
        "ζομαι" => [Σῠνᾰγω 20, Λογῐζομαι 5, Ἀνᾰγω 2, Ἀγωνιζομαι 2, Ἀνατρεχω 1],
        "λομαι" => [Σῠνᾰγω 4, Ἀνατρεχω 3],
        "ινομαι" => [Σῠνᾰγω 5, Ἀνατρεχω 3],
        "οομαι" => [Προσερχομαι 4, Σῠνᾰγω 3, Χρᾰομαι 3, Δεξῐοομαι 1],
        "ρομαι" => [Ἀνᾰγω 4, Σῠνᾰγω 3, Λογῐζομαι 2, Ἀνατρεχω 1],
        "χομαι" => [Πᾰρερχομαι 11, Σῠνᾰγω 9, Προσερχομαι 2, Λογῐζομαι 2, Ἀνᾰβλᾰστᾰνω 1, Ἀνιημῐ 1],
        "μι" => [Ἀνῐστημῐ 24, Ζωννῡμῐ 22, Τῐθημῐ 17, Ῥηγνῡμῐ 8, Μετειμι 6, Σῠνᾰγω 5, Ἀφῑημῐ 4, Ὀμνῡμῐ 4, Ἐχω 2, Πᾰρερχομαι 2, Εἰμῐ 2, Ἐπορνῡμῐ 2, Ἀξῐοω 1, Ἀνατρεχω 1, Ἀνιημῐ 1, Προσᾰγω 1, Κᾰθῑημῐ 1, Περνημῐ 1, Ἐνῑημῐ 1],
        "ημι" => [Ἀνῐστημῐ 24, Τῐθημῐ 10, Ἀφῑημῐ 4, Πᾰρερχομαι 2, Ἐχω 1, Ἀξῐοω 1, Ζωννῡμῐ 1, Εἰμῐ 1, Ἀνιημῐ 1, Προσᾰγω 1, Κᾰθῑημῐ 1, Περνημῐ 1, Ἐνῑημῐ 1],
        "θημι" => [Τῐθημῐ 9],
        "τημι" => [Ἀνῐστημῐ 19, Ζωννῡμῐ 1],
        "ιμι" => [Τῐθημῐ 7, Ῥηγνῡμῐ 6, Μετειμι 6, Ἐχω 1, Σῠνᾰγω 1, Εἰμῐ 1],
        "υμι" => [Ζωννῡμῐ 21, Ὀμνῡμῐ 4, Ῥηγνῡμῐ 2, Ἐπορνῡμῐ 2, Σῠνᾰγω 1, Ἀνατρεχω 1],
        "ωμι" => [Σῠνᾰγω 3],
        "οι" => [Ἐχω 2],
        "ν" => [Σῠνᾰγω 16, Ἀπειπον 4, Ἀνᾰβλᾰστᾰνω 3, Εἰδον 3, Προειπον 3, Φευγω 2, Στειχω 1],
        "πον" => [Ἀπειπον 4, Προειπον 3, Εἰδον 1],
        "ω" => [Ἐχω 796, Ποιεω 274, Ἀξῐοω 209, Καθιζω 165, Ὁρῐζω 56, Σῠνᾰγω 34, Στειχω 20, Ἀνατρεχω 16, Ἀνᾰγω 16, Πᾰρεχω 9, Ἀναιρεω 8, Γῡροω 7, Μῐμνησκω 7, Περῐοραω 5, Ἐνδεω 5, Ὑπᾰρχω 5, Χεω 5, Ἐξευρῐσκω 4, Προωθεω 4, Προβαλλω 4, Λᾰμβᾰνω 4, Φευγω 3, Δει 3, Τελεω 3, Πᾰρᾰκᾰλεω 3, Κᾰτᾰβαινω 3, Προϊσχω 3, Ἀνᾰβλᾰστᾰνω 2, Εἰμῐ 2, Ἀντιλεγω 2, Ἐνδῠω 2, Δᾰμαζω 2, Προσερχομαι 1, Χρᾰομαι 1, Εἰδον 1, Προσᾰγω 1, Ἀρᾰρῐσκω 1, Ζω 1, Ῥαινω 1, Κῐω 1, Διπλοω 1, Ὠχρῐω 1, Ἀπολᾰμβᾰνω 1, Μειδᾰω 1, Δρᾱω 1, Περθω 1],
        "αω" => [Ποιεω 58, Ἀξῐοω 34, Ἐχω 24, Περῐοραω 4, Προωθεω 2, Λᾰμβᾰνω 2, Σῠνᾰγω 1, Χρᾰομαι 1, Ἐξευρῐσκω 1, Μειδᾰω 1, Δρᾱω 1],
        "οραω" => [Περῐοραω 4, Λᾰμβᾰνω 2, Ἀξῐοω 1, Ἐξευρῐσκω 1],
        "βω" => [Ἐχω 11],
        "γω" => [Ἐχω 30, Ἀνᾰγω 8, Στειχω 4, Σῠνᾰγω 2, Καθιζω 1, Φευγω 1, Ἐξευρῐσκω 1, Προσᾰγω 1, Ἀντιλεγω 1],
        "αγω" => [Ἀνᾰγω 8, Σῠνᾰγω 2, Στειχω 2, Προσᾰγω 1],
        "δω" => [Ἐχω 19, Μῐμνησκω 1],
        "εω" => [Ποιεω 165, Ἀξῐοω 147, Ἐχω 37, Ἀναιρεω 8, Χεω 5, Γῡροω 4, Ἐνδεω 4, Καθιζω 3, Τελεω 3, Πᾰρᾰκᾰλεω 3, Προωθεω 2, Σῠνᾰγω 1, Ὁρῐζω 1, Ἀνᾰγω 1, Περῐοραω 1],
        "γεω" => [Ποιεω 27, Ἀξῐοω 12, Ἐχω 1],
        "νδεω" => [Ἐνδεω 2, Ποιεω 1],
        "ικεω" => [Ἀξῐοω 10, Ἐχω 1, Ποιεω 1],
        "αλεω" => [Ἀξῐοω 6, Πᾰρᾰκᾰλεω 3, Ἐχω 2, Ποιεω 1, Καθιζω 1],
        "ρεω" => [Ποιεω 30, Ἀξῐοω 9, Ἐχω 8, Ἀναιρεω 8, Ὁρῐζω 1, Ἀνᾰγω 1, Γῡροω 1, Τελεω 1],
        "ιρεω" => [Ἀναιρεω 8, Ἐχω 2, Ἀνᾰγω 1],
        "τεω" => [Ἀξῐοω 22, Ποιεω 13, Ἐχω 2],
        "ζω" => [Ἐχω 150, Καθιζω 115, Ὁρῐζω 9, Εἰμῐ 2, Δᾰμαζω 1, Ζω 1],
        "αζω" => [Ἐχω 93, Ὁρῐζω 5, Εἰμῐ 1, Δᾰμαζω 1],
        "ιζω" => [Καθιζω 114, Ἐχω 40, Ὁρῐζω 3],
        "υζω" => [Ἐχω 8],
        "θω" => [Ἐχω 20, Σῠνᾰγω 1, Στειχω 1, Περθω 1],
        "ιω" => [Ἐχω 27, Καθιζω 1, Ὁρῐζω 1, Κῐω 1, Ὠχρῐω 1],
        "κω" => [Ἐχω 39, Ὁρῐζω 6, Μῐμνησκω 4, Ὑπᾰρχω 3, Ἐξευρῐσκω 2, Δει 1, Λᾰμβᾰνω 1, Προϊσχω 1, Ἀρᾰρῐσκω 1],
        "ηκω" => [Ἐχω 6, Ὑπᾰρχω 3],
        "λω" => [Ἐχω 22, Καθιζω 12, Προβαλλω 4],
        "βαλλω" => [Προβαλλω 4],
        "ελλω" => [Καθιζω 8, Ἐχω 3],
        "νω" => [Ἐχω 48, Ὁρῐζω 35, Καθιζω 16, Ἀνατρεχω 14, Σῠνᾰγω 12, Στειχω 7, Ἀνᾰγω 6, Κᾰτᾰβαινω 3, Ἀνᾰβλᾰστᾰνω 2, Δει 1, Λᾰμβᾰνω 1, Δᾰμαζω 1, Ῥαινω 1, Ἀπολᾰμβᾰνω 1],
        "ανω" => [Ἐχω 23, Ἀνᾰγω 6, Στειχω 6, Σῠνᾰγω 1, Ἀνᾰβλᾰστᾰνω 1, Λᾰμβᾰνω 1, Ἀπολᾰμβᾰνω 1],
        "βαινω" => [Κᾰτᾰβαινω 3, Ἐχω 2, Σῠνᾰγω 1, Ἀνᾰβλᾰστᾰνω 1],
        "οω" => [Ποιεω 51, Ἀξῐοω 28, Ἐχω 15, Γῡροω 3, Σῠνᾰγω 1, Προσερχομαι 1, Ἐνδεω 1, Διπλοω 1],
        "τοω" => [Ποιεω 6],
        "πω" => [Ἐχω 21, Στειχω 3, Εἰδον 1, Προϊσχω 1, Ἐνδῠω 1],
        "ιπω" => [Στειχω 3, Ἐχω 1],
        "ρω" => [Ἐχω 28, Καθιζω 15, Σῠνᾰγω 4, Ὁρῐζω 2],
        "ερω" => [Ἐχω 9, Σῠνᾰγω 4, Καθιζω 1],
        "σω" => [Ἐχω 55, Στειχω 2, Μῐμνησκω 2],
        "τω" => [Ἐχω 54, Σῠνᾰγω 4, Καθιζω 1, Ὁρῐζω 1, Στειχω 1, Πᾰρεχω 1],
        "υω" => [Ἐχω 151, Σῠνᾰγω 7, Φευγω 1, Ἀντιλεγω 1, Ἐνδῠω 1],
        "λυω" => [Ἐχω 6, Σῠνᾰγω 5, Φευγω 1],
        "φω" => [Ἐχω 17],
        "χω" => [Ἐχω 19, Πᾰρεχω 8, Ἀνατρεχω 2, Στειχω 2, Ὑπᾰρχω 2, Σῠνᾰγω 1, Ὁρῐζω 1, Ἀνᾰγω 1, Φευγω 1, Προϊσχω 1],
    }
    listed {
        Ἐχω => [
            "αγνευω", "αγρεω", "αδω", "αειδω", "αειρω", "αεξω", "αθανατιζω", "αθροιζω", "αισσω",
            "αιτιζω", "αιχμαζω", "ακοντιζω", "ακουω", "αλειφω", "αλεξω", "αλιευω", "αλιζω",
            "αλφανω", "αμειβω", "αμφικαλυπτω", "αναβοαω", "αναγκαζω", "αναισσω", "αναλισκω",
            "αναψυχω", "ανδανω", "ανοιγω", "ανορουω", "αντεπιβουλευω", "αντεπιπλεω", "ανυω",
            "απαγχω", "απακριβοω", "απαρεσκω", "αποδυω", "αποθραυω", "αποκαλυπτω", "απολυτροω",
            "απτω", "αρδω", "αρεσκω", "αριθμεω", "αρμοζω", "αροω", "αρπαζω", "αρχω", "αστραπτω",
            "ατιταλλω", "αυξανω", "αυω", "αφυπνιζω", "βαπτιζω", "βασταζω", "βδεω", "βιβαζω",
            "βινεω", "βινητιαω", "βλαπτω", "βλαστανω", "βλεπω", "βλιττω", "βλυζω", "βρασσω",
            "βρεχω", "βρυαζω", "βρυκω", "βρυχω", "γαμιζω", "γαναω", "γανυμαι", "γηρασκω",
            "γιγνομαι", "γλυφω", "γναμπτω", "γοαω", "γραω", "γρυλιζω", "δαιζω", "δαρθανω",
            "δειγματιζω", "δειδω", "δεμω", "δηιοω", "δηοω", "διαβαινω", "διαιταω", "διαλεγω",
            "διαμηνυω", "διαπερθω", "διαρκεω", "διαρπαζω", "διασκευαζω", "διασωζω", "διαφερω",
            "διαφορεω", "διαχεω", "διδασκω", "διδρασκω", "δικαζω", "δοξαζω", "δραπετευω", "δυπτω",
            "δυω", "εαω", "εγκαταλεγω", "εδω", "εθελω", "εικαζω", "εικω", "ειλω", "ειμι", "ειρω",
            "εισακουω", "εκγαμιζω", "εκδιωκω", "εκδυω", "εκκρυπτω", "εκλεγω", "εκφερω", "ελαυνω",
            "ελαω", "ελεγχω", "ελεεω", "ελελιζω", "ελκυω", "ελκω", "ελπω", "εμεω", "εμπαιζω",
            "εναριζω", "εντυγχανω", "ενυπνιαζω", "εξαγρεω", "εξαρπαζω", "εξαρταω", "εξαρτυω",
            "εξασθενεω", "εξεστι", "εξεταζω", "εξυπνιζω", "εορταζω", "επαισσω", "επαπολυω",
            "επαρχω", "επειγω", "επενδυνω", "επιγιγνωσκω", "επιληθω", "επιφερω", "επιχειρεω",
            "επονομαζω", "εργω", "ερδω", "ερειδω", "ερειπω", "ερεσσω", "ερευθω", "ερεφω", "ερπω",
            "ερρω", "ερυθραινω", "ερυκω", "ερυω", "εσθιω", "ευδω", "εφανδανω", "εφελκω", "εχθω",
            "εχω", "εψω", "ζωοποιεω", "ηβαω", "ηδυνω", "θαλλω", "θαπτω", "θαρρεω", "θιγγανω",
            "θναισκω", "θοαζω", "θρασσω", "θραυω", "θυω", "θωαδδω", "θωαζω", "θωαω", "θωεω", "ιζω",
            "ικω", "ιναω", "ιουδαιζω", "ισοθεοω", "ιχαναω", "ιχθυαω", "καθευδω", "καθημαι",
            "καθιζανω", "καιω", "κακοω", "καλεω", "καλυπτω", "καμπτω", "καπτω", "καταβοαω",
            "καταδιωκω", "καταδυω", "κατακλαω", "καταλεγω", "καταναγκαζω", "καταπαιδεραστεω",
            "καταργεω", "κατασκηνοω", "καταστρεφω", "καταφρονεω", "κατειργω", "κατεπειγω",
            "κατερυω", "κατηγορεω", "κατισχυω", "κατοικεω", "κεαζω", "κειμαι", "κελλω", "κευθω",
            "κηδω", "κλαζω", "κλειδοω", "κλεπτω", "κναπτω", "κνιζω", "κονιω", "κοπιαω", "κορυσσω",
            "κραζω", "κρατευω", "κρητιζω", "κρωζω", "κτιζω", "κυλινδω", "λαγαιω", "λαγχανω", "λαθω",
            "λαικαζω", "λαιφασσω", "λαμπω", "λανθανω", "λαπτω", "λασκω", "λατρειω", "λαφυσσω",
            "λαχαινω", "λεγω", "λιζω", "λιμαινω", "λιμναζω", "λουω", "λυζω", "λυπεω", "λυω",
            "μανθανω", "μαρμαιρω", "μαστιζω", "μεθυσκω", "μειλισσω", "μελλω", "μελπω", "μελω",
            "μενω", "μετακαλεω", "μεταλαγχανω", "μεταφερω", "μηδιζω", "μηχανορραφεω", "μυκτηριζω",
            "μωλεω", "ναιω", "νασσω", "νηστευω", "νιζω", "νοσοκομεω", "νουθετεω", "ξεω",
            "ξυγκινδυνευω", "ξυμφερω", "ξυσκοταζω", "ξυσσωζω", "ξυστρατευω", "οικειοω", "οιμωζω",
            "ολισθανω", "ομοιοω", "ονομαζω", "ορεγω", "ορυσσω", "οφειλω", "οφελλω", "παγιδευω",
            "παιζω", "παλλω", "παραλαμβανω", "παρατυγχανω", "πατασσω", "πεδαω", "πειθω", "πειρω",
            "πεκω", "πεπνυμαι", "περιθαλπω", "περικλειω", "πεσσω", "πιεζω", "πλαζω", "πλεκω",
            "πληθω", "πλησσω", "πλωω", "πνιγω", "ποθεω", "πραδδω", "πρασσω", "πραττω", "πρηθω",
            "προετοιμαζω", "προμηνυω", "προοφειλω", "προσαυδαω", "προυφειλω", "πταιω", "πτησσω",
            "πτισσω", "πτοεω", "πτυσσω", "πτυω", "πυρραζω", "πωλεω", "ραπτω", "ρεζω", "ρεμβω",
            "ρεπω", "ριπταζω", "ριπτω", "ρωμαιζω", "σαβαζω", "σαιρω", "σαμαινω", "σαττω", "σευω",
            "σηθω", "σηκοω", "σημειοω", "σηπω", "σιζω", "σκανδαλιζω", "σκαπτω", "σκηπτω", "σκυλευω",
            "σκυλλω", "σμηχω", "σπενδω", "σπερχω", "σπιζω", "σταθμαω", "στασιαζω", "στεργω",
            "στεφω", "στιγματιζω", "στιζω", "στιλβω", "στραβιζω", "στρεφω", "στυω", "συγκινδυνευω",
            "συγκρυπτω", "συμβουλευω", "συμφερω", "συναναστρεφω", "συναπτω", "συναρπαζω",
            "συνθραυω", "συντειχιζω", "συντυγχανω", "σφιγγω", "σφυζω", "σχαζω", "σχεδιαζω", "σχιζω",
            "ταρβεω", "ταρχυω", "τευχω", "τηκω", "τινασσω", "τινω", "τρεφω", "τρεω", "τριαζω",
            "τριβω", "τριζω", "τρυγαω", "τρυφαω", "τυγχανω", "τυμβευω", "τυπτω", "τυφω", "υπακουω",
            "υπεκφευγω", "υπεραττικιζω", "υπονοεω", "υποφερω", "υω", "φαινω", "φαρω", "φερβω",
            "φερω", "φημι", "φθανω", "φλεω", "φοινικιζω", "φρασσω", "φρισσω", "φυλασσω", "φυω",
            "χαιρω", "χαλαω", "χανδανω", "χαοω", "χατιζω", "χολοω", "χρησιμευω", "ψεγω", "ψηλαφαω",
            "ψυχω",
        ],
        Ποιεω => [
            "βιοω", "βοαω", "γηθεω", "γυμνοω", "δεω", "διακονεω", "δουπεω", "εκλυτροω", "εκχεω",
            "ζητεω", "ζωογονεω", "θυμιαω", "καναχεω", "κεντεω", "κινεω", "κλαω", "κομαω", "κοσμεω",
            "κρατεω", "κρετεω", "κροτεω", "κτυπεω", "λαλεω", "λαρκοφορεω", "λινοστατεω",
            "λογοθετεω", "λουτιαω", "μηχαναω", "μισεω", "μοσχοποιεω", "ναω", "νεαω", "νεικεω",
            "νεω", "νοστεω", "ξυνναυμαχεω", "ουρεω", "παιδεραστεω", "παταγεω", "πατεω", "πειναω",
            "πλεονεκτεω", "πονεω", "ρεω", "ριγεω", "σμαραγεω", "σμαω", "σπαω", "συμμαχεω", "συνδεω",
            "συνναυμαχεω", "τελεοδρομεω", "τελευταω", "τοποθετεω", "τραγωδεω", "τρωγλοδυτεω",
            "φορεω", "χαριτοω", "χοω",
        ],
        Ἀξῐοω => [
            "αγαθοποιεω", "αγαλλιαω", "αγαπαω", "αγκυλοω", "αγνοεω", "αγορανομεω", "αγραυλεω",
            "αγρυπνεω", "αδελφοκτονεω", "αδηλοω", "αδημονεω", "αδικεω", "αθλεω", "αθυμεω", "αινεω",
            "αισχοω", "αισχρουργεω", "αιχμαλοω", "ακηδεω", "ακολουθεω", "ακοναω", "ακριβοω",
            "ακριτομυθεω", "αλγεω", "αλεω", "αλθεω", "αλλοιοω", "αλλοτριοω", "αμαυροω", "αμαω",
            "αμελεω", "αμορβεω", "ανακαλεω", "ανθεω", "ανοικοδομεω", "ανταω", "αντεραω", "αντιαω",
            "αντλεω", "αξιοω", "αοσσεω", "απαγχοναω", "απαγχονεω", "απαξιοω", "απασχολεω", "απαταω",
            "απειθεω", "απειλεω", "απελευθεροω", "απεραω", "απλοω", "απορεω", "απωθεω", "αργεω",
            "αρκεω", "αρρητοποιεω", "αρρητουργεω", "αρταω", "ασαω", "ασθενεω", "ασκεω", "ασχαλαω",
            "ασχολεω", "ατεχνεω", "ατυχεω", "αυδαω", "αυλεω", "γεωμετρεω", "γλαγαω", "γλωττοδεψεω",
            "γλωττοποιεω", "διασκοπεω", "διοικοδομεω", "δοκεω", "εγκαλεω", "ειλεω", "ελασσοω",
            "ελευθεροω", "εμπιμπρημι", "εμπολαω", "εξακολουθεω", "εξεραω", "εξισοω", "εξομολογεω",
            "επαινεω", "επαλθεω", "επαναχωρεω", "επερωταω", "επευφημεω", "επισκοπεω", "επουλοω",
            "εραω", "ερευναω", "ερημοω", "ερωταω", "ετεροζυγεω", "ευδοκεω", "ευθενεω", "ευθηνεω",
            "ευλογεω", "ευμενεω", "ευναω", "ευτυχεω", "εφοραω", "εφορμαω", "εφορμεω", "ηθεω",
            "ηθολογεω", "ηλοω", "ηρεμεω", "ηχεω", "ιδροω", "ινεω", "ισορροπεω", "ιστορεω",
            "ιχθυολογεω", "καταπετροω", "κατηχεω", "κατοικοδομεω", "κατοικονομεω", "κατοικοφθορεω",
            "κολοβοω", "κομεω", "κορεω", "κραδαω", "κυβισταω", "μεγαλογραφεω", "μικρογραφεω",
            "μοναρχεω", "νεκραγωγεω", "ξενοκτονεω", "ξυναδικεω", "ξυνοικοδομεω", "οδηγεω", "οιδεω",
            "οικοδομεω", "οικονομεω", "οικοφθορεω", "οκνεω", "ολιγαρχεω", "ολιγοψυχεω", "ομιλεω",
            "ομολογεω", "οπταω", "οργαω", "ορθοω", "ορμαω", "ορμεω", "ορρωδεω", "ορυζοτροφεω",
            "ουταω", "οχεω", "οψωνεω", "πανηγυριαρχεω", "παραινεω", "παραμελεω", "προκαλεω",
            "προσκαλεω", "σαοω", "σκιαω", "σοεω", "σπαταλαω", "σταυροω", "συναδικεω",
            "συνοικοδομεω", "τελειοω", "τημελεω", "τηταω", "υμνεω", "υπαναχωρεω", "υπερνικαω",
            "υπνοω", "υστερεω", "υψοω", "φανεροω", "χραισμεω", "ψιλογραφεω", "ψιλοποιεω", "ωθεω",
            "ωφελεω",
        ],
        Σῠνᾰγω => [
            "ααω", "αιδομαι", "αιτιαομαι", "αλινω", "αλυω", "αναινομαι", "αναπτω", "ανταναλυω",
            "ανταποδιδωμι", "απαλθαινομαι", "απαμειβομαι", "απευχομαι", "αποπερδομαι", "ασπαζομαι",
            "αφραινω", "αχθομαι", "βαμβαινω", "βλεμεαινω", "γεγενησθω", "δειλομαι", "δερκομαι",
            "διακειμαι", "διαπυνθανομαι", "διδωμι", "δυναμαι", "ειλυω", "εναντιοομαι", "εξαναλυω",
            "εξεργαζομαι", "επαλθαινω", "επαναλυω", "επιλαμβανω", "επιμελεομαι", "επισευω",
            "επισυναπτω", "επιτρεχω", "εποιχομαι", "επομαι", "εποτρυνω", "εργαζομαι", "ερευγομαι",
            "ερχομαι", "ευθυνω", "ευχομαι", "ηδομαι", "ιθυνω", "ιλασκομαι", "καθαπτω", "καινυμαι",
            "καλλυνω", "καταχραομαι", "κατεργαζομαι", "κατοικειοομαι", "κελομαι", "κταομαι",
            "λεχομαι", "ληζομαι", "λιαζομαι", "λισσομαι", "μαντευομαι", "μαστιγοω", "μειρομαι",
            "μεμφομαι", "μηδομαι", "νισσομαι", "ξυναγω", "ξυνεργαζομαι", "οδυσσομαι", "οιομαι",
            "οιχομαι", "ολλυμι", "ομαδεω", "ομνυω", "ορμαινω", "οσφραινομαι", "παραδιδωμι",
            "παραιτεομαι", "περδομαι", "περιφερω", "πετομαι", "πλισσομαι", "προσφερω", "προφερω",
            "πυνθανομαι", "σεβομαι", "σκεπτομαι", "σκυδμαινω", "στοχαζομαι", "συναγω",
            "συνεργαζομαι", "τεθνηκετω", "τεθνηκοιη", "τεθνηκοιησ", "τεθνηκοιμι", "τερσομαι",
            "υπερφερω", "υπισχνεομαι", "φθεγγομαι", "χαζομαι",
        ],
        Καθιζω => [
            "αγγελλω", "αγειρω", "αγνιζω", "αθροιζω", "αναποδιζω", "ανεγειρω", "ανταιρω",
            "αντεγειρω", "απαγχονιζω", "αρχαιζω", "αττικιζω", "αφοριζω", "βραχυνω", "δερω",
            "διαιρω", "διευθυνω", "εγειρω", "ελληνιζω", "ελπιζω", "εξαιρω", "εξαφανιζω", "επαιρω",
            "επικαλεω", "επιφαινω", "ερεθιζω", "ευαγγελιζω", "ευρυνω", "ιαλλω", "καθαιρω", "καθιζω",
            "καπνιζω", "καταικιζω", "καταιρω", "κατευθυνω", "κειρω", "κλαιω", "κλινω", "κρατυνω",
            "κρινω", "κτεινω", "κυπτω", "λεγω", "μακαριζω", "μεριζω", "νεμω", "νεω", "ξηραινω",
            "ξυμμενω", "ξυνοικιζω", "οικιζω", "ομφυνω", "οπλιζω", "περιτειχιζω", "πνεω", "ποδιζω",
            "ποιμαινω", "πραυνω", "προοριζω", "ραντιζω", "ραπιζω", "ρυπαινω", "σκελλω", "σολοικιζω",
            "σπειρω", "στελλω", "στηριζω", "συγχρονιζω", "συναλιζω", "συνοικιζω", "συρω", "σφαλλω",
            "τιλλω", "υποστηριζω", "φθειρω", "φροντιζω", "χεζω", "χλιαινω", "ψαλλω",
        ],
        Ὁρῐζω => [
            "αγοραζω", "αιρω", "αμαλδυνω", "βαθυνω", "βαρυνω", "βλωσκω", "βραδυνω", "γιγνωσκω",
            "ειρω", "εκρεω", "εκτεινω", "επαμυνω", "επισκευαζω", "εριδαινω", "ετοιμαζω", "θεινω",
            "θνησκω", "θρωσκω", "καινω", "καμνω", "καταθνησκω", "κερδαινω", "κραινω", "κυμαινω",
            "λεπτυνω", "λευκαινω", "μαραινω", "μελαινω", "μηκυνω", "μηνιω", "μιαινω", "μολυνω",
            "μωραινω", "ξαινω", "οριζω", "παχυνω", "πελαζω", "περαινω", "περιτρεχω", "πημαινω",
            "πιαινω", "πινω", "πιπτω", "πλατυνω", "πληθυνω", "πλυνω", "πορσυνω", "ροδιζω",
            "σημαινω", "σκιαζω", "σωζω", "τεινω", "τεμνω", "χαλεπαινω", "χαριζω", "χασκω",
        ],
        Ἀνῐστημῐ => [
            "αγαμαι", "αμφιστημι", "ανθιστημι", "ανιστημι", "απανιστημι", "εγκαθιστημι", "ενιστημι",
            "εξιστημι", "εραμαι", "εφιστημι", "ιστημι", "καθιστημι", "κιδναμαι", "μεθιστημι",
            "ξυνιστημι", "ονινημι", "περιιστημι", "πιμπλημι", "πιμπρημι", "προιστημι", "συνιστημι",
            "υφιστημι",
        ],
        Ἀνατρεχω => [
            "αισχυνω", "αλθαινω", "αλλομαι", "αμβλυνω", "αμυνω", "ανατρεχω", "ανταποκρινομαι",
            "εξοτρυνω", "ευφραινω", "εφαλλομαι", "κατατρεχω", "μαινομαι", "μεθαλλομαι", "ονομαινω",
            "οξυνω", "παροξυνω", "παροτρυνω", "σκεδαννυμι", "τεκμαιρομαι", "τεκταινομαι",
            "τετραινω", "υγιαινω", "υδραινω", "υποκοριζομαι", "υφαινω",
        ],
        Ἀνᾰγω => [
            "αιρεω", "αμαρτανω", "αναγω", "ανειρομαι", "ανεχω", "ανταναγω", "αρνυμαι", "αφαμαρτανω",
            "εζομαι", "εξερομαι", "επαγω", "επερομαι", "ερομαι", "καθεζομαι", "καταγω",
            "ξυλλαμβανω", "παραγω", "προλαμβανω", "προσλαμβανω", "υπολαμβανω",
        ],
        Στειχω => [
            "αγω", "αναλαμβανω", "δακνω", "διαλειπω", "εεργω", "εισαγω", "ελλειπω", "επαναλαμβανω",
            "θωρησσω", "καταλαμβανω", "κεκαδον", "λειπω", "ληθω", "μεταλαμβανω", "οιδανω", "πασχω",
            "προκαταλαμβανω", "στειχω", "ταρασσω", "τικτω", "τρωγω", "υπογιγνομαι",
        ],
        Ζωννῡμῐ => [
            "ανοιγνυμι", "δεικνυμι", "διιστημι", "εμπηγνυμι", "εννυμι", "κεραννυμι", "κορεννυμι",
            "κρεμαννυμι", "μιγνυμι", "ορνυμι", "πεταννυμι", "πηγνυμι", "προσμειγνυμι", "σβεννυμι",
            "στρωννυμι",
        ],
        Τῐθημῐ => [
            "απειμι", "διατιθημι", "εκτιθημι", "ενειμι", "επειμι", "επεντιθημι", "ιημι",
            "κατακειμαι", "κατατιθημι", "μετειμι", "ξυγκειμαι", "παρατιθημι", "παρειμι", "προειμι",
            "προκειμαι", "συγκειμαι", "συνειμι", "τιθημι", "υπεκτιθεμαι",
        ],
        Προσερχομαι => [
            "αλεομαι", "αμηχανοποιεομαι", "απιχθυοομαι", "διπλασιοομαι", "επεξηγεομαι",
            "ευλαβεομαι", "κατερχομαι", "μηκαομαι", "μναομαι", "νεομαι", "ξυνεπομαι", "οικειοομαι",
            "προσερχομαι", "στραγγαλοομαι", "συνεπομαι", "χαλαροω", "χρη",
        ],
        Ἡγεομαι => [
            "αιδεομαι", "ακροαομαι", "απαρνεομαι", "αραομαι", "δατεομαι", "ευνομεομαι", "ησσαομαι",
            "ιαομαι", "μασαομαι", "πατεομαι",
        ],
        Χρᾰομαι => [
            "απαυραω", "δηλεομαι", "δημοκρατεομαι", "διηγεομαι", "λαχνοομαι", "λουτροομαι",
            "μηχαναομαι", "μιμεομαι", "μωκαομαι", "πλουτοκρατεομαι", "τεχναομαι", "χειροομαι",
            "χραομαι",
        ],
        Πᾰρερχομαι => [
            "απερχομαι", "διερχομαι", "εισερχομαι", "εξερχομαι", "επανιημι", "επεξερχομαι",
            "επερχομαι", "εφιημι", "μετερχομαι", "ξυνερχομαι", "παρερχομαι", "προερχομαι",
            "συνερχομαι",
        ],
        Λογῐζομαι => [
            "αναχρονιζομαι", "απεχθανομαι", "δεχομαι", "διαγωνιζομαι", "λογιζομαι", "οδυρομαι",
            "ολοφυρομαι", "συμμαχομαι", "υπολογιζομαι", "χαριζομαι",
        ],
        Ἀναιρεω => [
            "αναιρεω", "αφαιρεω", "αφικνεομαι", "διαιρεω", "εξαιρεω", "ικνεομαι", "καθαιρεω",
            "ξυναιρεω", "συναιρεω", "υφαιρεω",
        ],
        Ῥηγνῡμῐ => [
            "κατειμι", "ξυνοιδα", "ξυρρηγνυμι", "παρειμι", "περιειμι", "προειμι", "προοιδα",
            "προσειμι", "ρηγνυμι", "συνειμι",
        ],
        Πᾰρεχω => [
            "αντεχω", "απεχω", "εξαπτω", "επεχω", "κατεχω", "μετεχω", "παρεχω", "περιεχω",
            "προσεχω",
        ],
        Ἀνᾰβλᾰστᾰνω => [
            "αναβλαστανω", "εισαναβαινω", "επανερχομαι", "επεφνον", "επορον", "εφαγον", "πταρνυμαι",
        ],
        Γῡροω => [
            "γυροω", "καλλιγραφεω", "λακωνομανεω", "προσχωρεω", "πυροω", "ραφανιδοω", "ροφεω",
        ],
        Μῐμνησκω => [
            "αμερδω", "αμυσσω", "αφυσσω", "βιβρωσκω", "μιμνησκω", "πιπρασκω", "τιτρωσκω",
        ],
        Μετειμι => [
            "απειμι", "εξειμι", "επειμι", "επεξειμι", "μετειμι", "περιειμι",
        ],
        Θεᾰομαι => [
            "αντιπαρατασσομαι", "γεγενημεθα", "γεγενησο", "διασευομαι", "θεαομαι",
        ],
        Περῐοραω => [
            "εισοραω", "καθοραω", "περιοραω", "προοραω", "προσφωνεω",
        ],
        Φευγω => [
            "δικειν", "κλυω", "μετεκιαθον", "τρεχω", "φευγω",
        ],
        Ἐνδεω => [
            "ενδεω", "κοινοω", "ποδοκτυπεω", "φυλακεω",
        ],
        Ὑπᾰρχω => [
            "ανηκω", "εξαρχω", "εφηκω", "προσηκω", "υπαρχω",
        ],
        Χεω => [
            "δεω", "ζεω", "θεω", "πλεω", "χεω",
        ],
        Δει => [
            "γινωσκω", "δει", "δηω", "πυρσαινω",
        ],
        Εἰμῐ => [
            "αναζω", "αποζω", "ειμι", "ημι",
        ],
        Ἐξευρῐσκω => [
            "απολεγω", "ενοραω", "εξευρισκω", "εφευρισκω",
        ],
        Ἀφῑημῐ => [
            "αφιημι", "ξυνιημι", "προιημι", "συνιημι",
        ],
        Εἰδον => [
            "ειδον", "ειπον", "εφεπω", "ηλθον",
        ],
        Ἀπειπον => [
            "απειπον", "εξειπον", "υπειπον",
        ],
        Προωθεω => [
            "απανταω", "επιμειδαω", "περισκοπεω", "προωθεω",
        ],
        Προβαλλω => [
            "βαλλω", "διαβαλλω", "εμβαλλω",
        ],
        Λᾰμβᾰνω => [
            "ευρισκω", "λαμβανω", "οραω", "παροραω",
        ],
        Ὀμνῡμῐ => [
            "ξυνομνυμι", "ομνυμι", "στορνυμι", "συνομνυμι",
        ],
        Ἀνιημῐ => [
            "αισθανομαι", "ανερχομαι", "ανιημι",
        ],
        Προειπον => [
            "παρειπον", "προειπον", "προσειπον",
        ],
        Τελεω => [
            "γαμεω", "στερεω", "τελεω",
        ],
        Πᾰρᾰκᾰλεω => [
            "κατακαλεω", "παρακαλεω", "συγκαλεω",
        ],
        Κᾰτᾰβαινω => [
            "επεκβαινω", "καταβαινω", "παραβαινω",
        ],
        Προϊσχω => [
            "διεπω", "καθελκω", "προισχω",
        ],
        Ἀγωνιζομαι => [
            "αγωνιζομαι", "ανταγωνιζομαι",
        ],
        Προσᾰγω => [
            "εξιημι", "προσαγω",
        ],
        Ἀρᾰρῐσκω => [
            "αραρισκω", "ωνεομαι",
        ],
        Ἐπορνῡμῐ => [
            "διαζωννυμι", "επορνυμι",
        ],
        Ἀντιλεγω => [
            "αντιλεγω", "προσαγορευω",
        ],
        Κᾰθῑημῐ => [
            "αλισκομαι", "καθιημι",
        ],
        Ἐνδῠω => [
            "ενδυω", "παρεκτρεπω",
        ],
        Δᾰμαζω => [
            "δαμαζω", "εξελαυνω",
        ],
        Περνημῐ => [
            "περνημι",
        ],
        Ἀλαομαι => [
            "αλαομαι",
        ],
        Ζω => [
            "ζω",
        ],
        Μωμᾰομαι => [
            "μωμαομαι",
        ],
        Ῥαινω => [
            "ραινω",
        ],
        Κῐω => [
            "κιω",
        ],
        Διπλοω => [
            "διπλοω",
        ],
        Ἐξικνεομαι => [
            "εξικνεομαι",
        ],
        Ἐνῑημῐ => [
            "ενιημι",
        ],
        Ὠχρῐω => [
            "ωχριω",
        ],
        Ἐπιμιμνησκομαι => [
            "επιμιμνησκομαι",
        ],
        Ἀπολᾰμβᾰνω => [
            "απολαμβανω",
        ],
        Μειδᾰω => [
            "μειδαω",
        ],
        Δεξῐοομαι => [
            "δεξιοομαι",
        ],
        Δρᾱω => [
            "δραω",
        ],
        Μῡκᾰομαι => [
            "μυκαομαι",
        ],
        Περθω => [
            "περθω",
        ],
    }
};

/// Per conjugation, the cells whose ending takes the circumflex when accented on
/// its last syllable (`θεοῦ`).
pub static CIRCUMFLEX: [Cow<'static, [u16]>; 282] = [
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ποιεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Μελλω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Βουλευω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        OPT_ACT_2_SG,
        OPT_ACT_3_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀξῐοω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Χρημᾰτῐζω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λεγομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Σκοπεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Φοιτᾰω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Δῐκᾰζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Τᾰσσω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ψηφῐζω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Φᾰντᾰζω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ληγω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Στᾰζω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ποικιλλω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Νῑκαω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κᾰτηχεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Χᾰλεπτω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐξηγεομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Πεμπω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πειρᾰζω
    Cow::Borrowed(&[]), // Θωᾰω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Μνημονευω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Πορσῡνω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Λογῐζομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
    ]), // Πᾰρῐστημῐ
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
    ]), // Μηκᾰομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Πρεσβευω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Αἰθω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ψῑλοω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Δῐοικεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζωννῡμῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐπᾰϊω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Βᾰδιζω
    Cow::Borrowed(&[]), // Πῠρσαινω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σαινω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Ὑπᾰγω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
    ]), // Δαμνημῐ
    Cow::Borrowed(&[]), // Δῐωκω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σφᾰλλω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀλῠω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζευγνῡμῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ὁμᾰρτεω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Χεω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_MID_2_SG,
        AORIST_IMPERATIVE_MID_2_SG,
    ]), // Ἀφῑημῐ
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Τειρω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σπευδω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Εὐφραινω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σειω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Νεμω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Στραγγᾰλοομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ζωγρᾰφεω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐξερχομαι
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Δαινῡμῐ
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Σῑνομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λῡω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Τελεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βουλομαι
    Cow::Borrowed(&[]), // Κᾰθιδρῡω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πλᾰσσω
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Μαχομαι
    Cow::Borrowed(&[]), // Λλῡμῐ
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Εἰρω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σκᾰνδᾰλῐζω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σοφῐζω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἀπειπον
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Λᾰγοθηρεω
    Cow::Borrowed(&[
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βαινω
    Cow::Borrowed(&[]), // Ἡκω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Τελλω
    Cow::Borrowed(&[]), // Φειδομαι
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ποιμαινω
    Cow::Borrowed(&[]), // Ἐπεξειμι
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG, INFINITIVE_AOR_ACT]), // Πᾰρεχω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Θηραω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ρρῑπτω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Ξῠλλᾰμβᾰνω
    Cow::Borrowed(&[
        IND_ACT_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        IMPERFECT_ACT_1_SG,
        IMPERFECT_ACT_3_SG,
    ]), // Περιειμι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Ἀποκωλῡω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐνᾰττῐκῐζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βῐᾰζομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πληττω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Χραω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πρεπω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Μᾰρτῠρεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐγγῐζω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀναιρεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σῠνοικῐζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θρῠπτω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Μετᾰλαμβᾰνω
    Cow::Borrowed(&[SUBJ_MID_2_SG, SUBJ_PASS_2_SG]), // Μᾰρνᾰμαι
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Μετερχομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἐξᾰκολουθεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Περαινω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐκκᾰλεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κοπτω
    Cow::Borrowed(&[]), // Λειβω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἐρωτᾰω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κρουω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀπαιτεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κηδευω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Θλαω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Μηκᾰομαι2
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐπᾰγγελλω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Προφερω
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Περῐτρεχω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Γελᾰω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Νεκραγωγεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀνᾰπτω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Πειρᾰω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πᾰρᾰλλᾰσσω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Πᾰροξῡνω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἐλᾰσσοω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
    ]), // Πᾰρᾰγῐγνομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κυκλοω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ψᾱω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐπαιρω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Βᾰθῠνω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐξορκῐζω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ὑπᾰνᾰχωρεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Στεινω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Προβαλλω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Φῡρω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Δηλεομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Φρᾰζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐργω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Εὐλαβεομαι
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἱζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Γρᾰφω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἡγεομαι
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Πῑαινω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀνᾰζω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Πλᾰναω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
    ]), // Ἐπῐτῐθημῐ
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κῠβισταω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Φλῡω
    Cow::Borrowed(&[]), // Ἐπευχομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κᾰθελκω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θλῑβω
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG, INFINITIVE_AOR_ACT]), // Κᾰτεχω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σῠνιστημῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἰαινω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
    ]), // Ἀφῐστημῐ
    Cow::Borrowed(&[]), // Δρᾰσσομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Πᾰρᾰκᾰλεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐξαιρω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀντᾰνᾰλῡω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Ἁμᾰρτᾰνω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κολᾰπτω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        PERFECT_SUBJ_ACT_1_SG,
        PERFECT_SUBJ_ACT_2_SG,
        PERFECT_SUBJ_ACT_3_SG,
    ]), // Ἀντῐκᾰθῐστημῐ
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἀντελπῐζω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σῠναιρεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Σταθμαω
    Cow::Borrowed(&[
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κνᾰω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Τρωγλοδῠτεω
    Cow::Borrowed(&[
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        PRESENT_IMPERATIVE_ACT_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ρρεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σσῳζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ρρηγνῡμῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θρεομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κηρῡσσω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Σειρεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Φᾰρμᾰσσω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θερᾰπευω
    Cow::Borrowed(&[]), // Ἐκφερω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐφᾰγον
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG, INFINITIVE_AOR_ACT]), // Εἰδον
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Πτᾰρνῠμαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ξυμπολεμεω
    Cow::Borrowed(&[]), // Κᾰτακειμαι
    Cow::Borrowed(&[SUBJ_ACT_1_SG, SUBJ_ACT_2_SG, SUBJ_ACT_3_SG]), // Ξῠνοιδᾰ
    Cow::Borrowed(&[]), // Συγκειμαι
    Cow::Borrowed(&[]), // Κορινθιαζομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Στεφανοω
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Συνεπομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Λαλαγεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ξυνναυμᾰχεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Μετᾰκᾰλεω
    Cow::Borrowed(&[]), // Επῐλῡω
    Cow::Borrowed(&[]), // Ερεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Στερεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀθῡρω
    Cow::Borrowed(&[]), // Ὀμνῠω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
    ]), // Αἰσθᾰνομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Τρυπαω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Μειδᾰω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀνᾰχρονῐζομαι
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Σῠμμᾰχομαι
    Cow::Borrowed(&[]), // Κᾰθημαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ἐπῐκᾰλεω
    Cow::Borrowed(&[SUBJ_ACT_3_SG]), // Χρη
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἠλθον
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Ἀρνυμαι
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπεφνον
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Μετεκῑᾰθον
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πεπνῡμαι
    Cow::Borrowed(&[]), // Περνημῐ
    Cow::Borrowed(&[
        SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐπῐστᾰμαι
    Cow::Borrowed(&[IMPERFECT_MID_2_SG, IMPERFECT_PASS_2_SG]), // Ἀπαυραω
    Cow::Borrowed(&[]), // Προκειμαι
    Cow::Borrowed(&[]), // Ἐπῐπειθομαι
    Cow::Borrowed(&[]), // Ἐπισευω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Δειμᾰτοω
    Cow::Borrowed(&[]), // Κορυσσω
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG, INFINITIVE_AOR_ACT]), // Κεκᾰδον
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κᾰτᾰκλαω
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Ἀγωνιζομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀπιστεω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Χᾰριζω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Διαφορεω
    Cow::Borrowed(&[]), // Τελεθω
    Cow::Borrowed(&[]), // Δῐᾰσευομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Φθιω
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
    ]), // Οικειοομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Συγκᾰκουργεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἀποστατεω
    Cow::Borrowed(&[]), // Γεγονοι
    Cow::Borrowed(&[]), // Γεγενησαι
    Cow::Borrowed(&[]), // Γεγενηται
    Cow::Borrowed(&[]), // Γεγενησθω
    Cow::Borrowed(&[]), // Γεγενησο
    Cow::Borrowed(&[]), // Γεγενησθον
    Cow::Borrowed(&[]), // Γεγενησθων
    Cow::Borrowed(&[]), // Γεγενηνται
    Cow::Borrowed(&[]), // Γεγενησθε
    Cow::Borrowed(&[]), // Γεγενημεθα
    Cow::Borrowed(&[]), // Τεθνηκας
    Cow::Borrowed(&[]), // Τεθνηκῃ
    Cow::Borrowed(&[]), // Τεθνηκοι
    Cow::Borrowed(&[]), // Τεθνηκοιη
    Cow::Borrowed(&[]), // Τεθνηκοιμι
    Cow::Borrowed(&[]), // Τεθνηκοιην
    Cow::Borrowed(&[]), // Τεθνηκοις
    Cow::Borrowed(&[]), // Τεθνηκοιης
    Cow::Borrowed(&[]), // Τεθνηκῃς
    Cow::Borrowed(&[]), // Τεθνηκετω
    Cow::Borrowed(&[]), // Τεθνηκαμεν
    Cow::Borrowed(&[]), // Τεθνηκωμεν
    Cow::Borrowed(&[]), // Τεθνηκοιμεν
    Cow::Borrowed(&[]), // Τεθνηκατε
    Cow::Borrowed(&[]), // Τεθνηκητε
    Cow::Borrowed(&[]), // Τεθνηκοιτε
    Cow::Borrowed(&[]), // Τεθνηκετε
    Cow::Borrowed(&[]), // Τεθνηκασι
    Cow::Borrowed(&[]), // Τεθνηκασιν
    Cow::Borrowed(&[]), // Τεθνηκωσι
    Cow::Borrowed(&[]), // Τεθνηκωσιν
    Cow::Borrowed(&[]), // Τεθνηκοιεν
    Cow::Borrowed(&[]), // Τεθνηκοντων
    Cow::Borrowed(&[]), // Τεθνηκατον
    Cow::Borrowed(&[]), // Τεθνηκητον
    Cow::Borrowed(&[]), // Τεθνηκοιτον
    Cow::Borrowed(&[]), // Τεθνηκοιτην
    Cow::Borrowed(&[]), // Τεθνηκετον
    Cow::Borrowed(&[]), // Τεθνηκετων
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀντιπαρατασσομαι
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπᾰνερχομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐπισκεπτομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κολυμβαω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Δῐκειν
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ὑπονοεω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀντᾰγωνιζομαι
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
    ]), // Διπλᾰσῐοομαι
    Cow::Borrowed(&[
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_IMPERATIVE_MID_2_SG,
    ]), // Ἐξικνεομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Καταπετροω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λαλαχευομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Μικρογρᾰφεω
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Λῐνοστᾰτεω
    Cow::Borrowed(&[]), // Ἀδησᾰ
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Ὑποκοριζομαι
    Cow::Borrowed(&[
        IND_ACT_1_SG,
        IND_ACT_2_SG,
        IND_ACT_3_SG,
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Ἰχᾰνᾰω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ᾰντᾰποκρῑνομαι
    Cow::Borrowed(&[
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ὑπεκτιθεμαι
    Cow::Borrowed(&[]), // Μᾰστῐγοω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βᾰρβᾰροομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐπιμιμνησκομαι
    Cow::Borrowed(&[]), // Εργεω
    Cow::Borrowed(&[]), // Ᾰνθρωπεω
    Cow::Borrowed(&[]), // Εισκᾰτοικεω
    Cow::Borrowed(&[]), // Εκπλεω
    Cow::Borrowed(&[]), // Δειδῐᾰ
    Cow::Borrowed(&[]), // Λανθανομαι
    Cow::Borrowed(&[]), // Τρᾰπω
];

/// The cells whose final `-αι`, `-οι` counts as long.
pub static LONG_FINALS: [u16; 5] = [
    OPT_ACT_3_SG,
    FUTURE_OPT_ACT_3_SG,
    AORIST_OPT_ACT_3_SG,
    PERFECT_OPT_ACT_3_SG,
    FUTURE_PERFECT_OPT_ACT_3_SG,
];
