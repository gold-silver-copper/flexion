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
pub static PATTERNS: [AccentPattern<'static>; 22] = [
    // 0, `ἐχω`: 827 words.
    pattern!("ἐχω", 827;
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
    future_ind_act_1: Recessive, Stem, Stem;
    future_ind_act_2: Recessive, Stem, Stem;
    future_ind_act_3: Recessive, Stem, Recessive;
    future_ind_mid_1: Recessive, Stem, Recessive;
    future_ind_mid_2: Recessive, Recessive, Recessive;
    future_ind_mid_3: Recessive, Recessive, Recessive;
    future_ind_pass_1: Recessive, Stem, Recessive;
    future_ind_pass_2: Recessive, Recessive, Recessive;
    future_ind_pass_3: Recessive, Recessive, Recessive;
    future_opt_act_1: Recessive, Stem, Stem;
    future_opt_act_2: Recessive, Stem, Stem;
    future_opt_act_3: Recessive, Recessive, Stem;
    future_opt_mid_1: Recessive, Stem, Recessive;
    future_opt_mid_2: Recessive, Recessive, Recessive;
    future_opt_mid_3: Recessive, Recessive, Recessive;
    future_opt_pass_1: Recessive, Stem, Recessive;
    future_opt_pass_2: Recessive, Recessive, Recessive;
    future_opt_pass_3: Recessive, Recessive, Recessive;
    aorist_ind_act_1: Recessive, Stem, Recessive;
    aorist_ind_act_2: Recessive, Recessive, Recessive;
    aorist_ind_act_3: Recessive, Recessive, Recessive;
    aorist_ind_mid_1: Stem, Stem, Stem;
    aorist_ind_mid_2: Recessive, Recessive, Recessive;
    aorist_ind_mid_3: Recessive, Stem, Recessive;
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
    pluperfect_act_1: Stem, Stem, Stem;
    pluperfect_act_2: Stem, Stem, Stem;
    pluperfect_act_3: Stem, Stem, Stem;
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
    // 1, `ποιεω`: 288 words. Like 0 (`ἐχω`), except in 13 cells.
    pattern!("ποιεω", 288, like 0;
    imperfect_act_1: _, _, Ending;
    imperfect_act_2: _, Ending, Ending;
    imperfect_mid_2: Ending, Ending, Ending;
    imperfect_mid_3: Ending, _, Ending;
    imperfect_pass_2: Ending, Ending, Ending;
    imperfect_pass_3: Ending, _, Ending;
    ),
    // 2, `ἀξῐοω`: 203 words. Like 1 (`ποιεω`), except in 70 cells.
    pattern!("ἀξῐοω", 203, like 1;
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
    // 3, `προβαλλω`: 138 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("προβαλλω", 138, like 0;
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
    // 4, `ὁρῐζω`: 72 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("ὁρῐζω", 72, like 0;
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
    // 5, `τῐθημῐ`: 29 words. Like 0 (`ἐχω`), except in 29 cells.
    pattern!("τῐθημῐ", 29, like 0;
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
    // 6, `ῥηγνῡμῐ`: 23 words. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("ῥηγνῡμῐ", 23, like 0;
    infinitive_pres: NextToLast, _, _;
    participle_pres: Ending, _, _;
    ),
    // 7, `ἀναιρεω`: 18 words. Like 0 (`ἐχω`), except in 91 cells.
    pattern!("ἀναιρεω", 18, like 0;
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
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_pres: Last, NextToLast, NextToLast;
    infinitive_aor: Last, NextToLast, _;
    participle_pres: Last, _, _;
    participle_aor: Last, _, _;
    ),
    // 8, `στειχω`: 14 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("στειχω", 14, like 0;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: Ending, Ending, _;
    participle_aor: Ending, _, _;
    ),
    // 9, `πᾰσχω`: 11 words. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("πᾰσχω", 11, like 0;
    infinitive_aor: Ending, _, _;
    participle_aor: Ending, _, _;
    ),
    // 10, `χεω`: 11 words. Like 0 (`ἐχω`), except in 9 cells.
    pattern!("χεω", 11, like 0;
    present_imperative_act_2: Stem, _, _;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: _, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, _;
    imperfect_pass_2: _, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, _;
    ),
    // 11, `ἀγω`: 10 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("ἀγω", 10, like 0;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: Last, NextToLast, _;
    participle_aor: Last, _, _;
    ),
    // 12, `ἐπεχω`: 10 words. Like 11 (`ἀγω`), except in 8 cells.
    pattern!("ἐπεχω", 10, like 11;
    imperfect_act_1: NextToLast, _, _;
    imperfect_act_2: NextToLast, _, _;
    imperfect_act_3: NextToLast, _, NextToLast;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    ),
    // 13, `ἐπερχομαι`: 8 words. Like 0 (`ἐχω`), except in 6 cells.
    pattern!("ἐπερχομαι", 8, like 0;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    infinitive_aor: Last, _, _;
    participle_aor: Last, _, _;
    ),
    // 14, `μῐμνησκω`: 7 words. Like 0 (`ἐχω`), except in 13 cells.
    pattern!("μῐμνησκω", 7, like 0;
    future_ind_act_1: _, _, Recessive;
    future_ind_act_2: _, Recessive, Recessive;
    future_ind_act_3: _, Recessive, _;
    future_opt_act_1: _, _, Recessive;
    future_opt_act_2: _, Recessive, Recessive;
    future_opt_act_3: _, _, Recessive;
    aorist_subj_pass_1: Stem, _, _;
    aorist_subj_pass_2: Stem, _, _;
    aorist_subj_pass_3: Stem, _, _;
    infinitive_aor: _, Recessive, _;
    participle_aor: Recessive, _, _;
    ),
    // 15, `ἀρᾰρῐσκω`: 6 words. Like 2 (`ἀξῐοω`), except in 37 cells.
    pattern!("ἀρᾰρῐσκω", 6, like 2;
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
    future_ind_act_1: _, _, Recessive;
    future_ind_act_2: _, Recessive, Recessive;
    future_ind_act_3: _, Recessive, _;
    future_opt_act_1: _, _, Recessive;
    future_opt_act_2: _, Recessive, Recessive;
    future_opt_act_3: _, _, Recessive;
    infinitive_pres: Stem, _, _;
    infinitive_aor: _, Recessive, _;
    participle_pres: Stem, _, _;
    participle_aor: Recessive, _, _;
    ),
    // 16, `ἐνῑημῐ`: 5 words. Like 6 (`ῥηγνῡμῐ`), except in 1 cell.
    pattern!("ἐνῑημῐ", 5, like 6;
    participle_pres: Last, _, _;
    ),
    // 17, `λᾰμβᾰνω`: 4 words. Like 0 (`ἐχω`), except in 6 cells.
    pattern!("λᾰμβᾰνω", 4, like 0;
    aorist_subj_pass_1: Stem, _, _;
    aorist_subj_pass_2: Stem, _, _;
    aorist_subj_pass_3: Stem, _, _;
    aorist_imperative_act_2: Stem, _, _;
    aorist_imperative_mid_2: Stem, _, _;
    infinitive_aor: Stem, _, _;
    ),
    // 18, `κᾰθῐστημῐ`: 4 words. Like 5 (`τῐθημῐ`), except in 12 cells.
    pattern!("κᾰθῐστημῐ", 4, like 5;
    future_ind_act_2: Last, NextToLast, NextToLast;
    future_ind_act_3: Last, NextToLast, _;
    future_ind_mid_2: Last, NextToLast, NextToLast;
    future_ind_mid_3: NextToLast, NextToLast, _;
    infinitive_fut: Last, NextToLast, _;
    ),
    // 19, `δᾰμαζω`: 1 word. Like 0 (`ἐχω`), except in 13 cells.
    pattern!("δᾰμαζω", 1, like 0;
    future_ind_mid_1: NextToLast, _, _;
    future_ind_mid_2: Stem, NextToLast, NextToLast;
    future_ind_mid_3: NextToLast, NextToLast, NextToLast;
    future_opt_mid_2: NextToLast, NextToLast, NextToLast;
    future_opt_mid_3: NextToLast, _, NextToLast;
    infinitive_fut: _, NextToLast, _;
    ),
    // 20, `περθω`: 1 word. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("περθω", 1, like 0;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: _, Ending, _;
    ),
    // 21, `προϊσχω`: 1 word. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("προϊσχω", 1, like 0;
    imperfect_act_1: Stem, _, _;
    imperfect_act_2: Stem, _, _;
    imperfect_act_3: Stem, _, Stem;
    ),
];

/// Every accent class: a pattern and the stem's accented syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentClass {
    /// Pattern `ἐχω`, the stem accented on its next-to-last: 687 words.
    Ἐχω,
    /// Pattern `ποιεω`, the stem accented on its next-to-last: 268 words.
    Ποιεω,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 3 from the end: 173 words.
    Ἀξῐοω,
    /// Pattern `ἐχω`, the stem accented on its syllable 3 from the end: 133 words.
    Οἰομαι,
    /// Pattern `προβαλλω`, the stem accented on its next-to-last: 130 words.
    Προβαλλω,
    /// Pattern `ὁρῐζω`, the stem accented on its next-to-last: 54 words.
    Ὁρῐζω,
    /// Pattern `τῐθημῐ`, the stem accented on its syllable 3 from the end: 29 words.
    Τῐθημῐ,
    /// Pattern `ῥηγνῡμῐ`, the stem accented on its syllable 3 from the end: 22 words.
    Ῥηγνῡμῐ,
    /// Pattern `ὁρῐζω`, the stem accented on its syllable 3 from the end: 18 words.
    Ἀμβλῡνω,
    /// Pattern `ποιεω`, the stem accented on its syllable 3 from the end: 16 words.
    Χρᾰομαι,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 4 from the end: 14 words.
    Ἡγεομαι,
    /// Pattern `ἀξῐοω`, never on the stem: 12 words.
    Εὐλαβεομαι,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 4 from the end: 10 words.
    Ἀναιρεω,
    /// Pattern `στειχω`, the stem accented on its next-to-last: 10 words.
    Στειχω,
    /// Pattern `χεω`, the stem accented on its next-to-last: 10 words.
    Χεω,
    /// Pattern `προβαλλω`, the stem accented on its syllable 3 from the end: 7 words.
    Λογῐζομαι,
    /// Pattern `μῐμνησκω`, the stem accented on its next-to-last: 7 words.
    Μῐμνησκω,
    /// Pattern `πᾰσχω`, the stem accented on its syllable 3 from the end: 6 words.
    Ἐπορον,
    /// Pattern `ἀγω`, the stem accented on its next-to-last: 6 words.
    Ἀγω,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 3 from the end: 5 words.
    Περῐοραω,
    /// Pattern `πᾰσχω`, the stem accented on its next-to-last: 5 words.
    Πᾰσχω,
    /// Pattern `ἐπερχομαι`, the stem accented on its syllable 4 from the end: 5 words.
    Ἐπερχομαι,
    /// Pattern `ἐχω`, the stem accented on the lemma's last syllable: 4 words.
    Δει,
    /// Pattern `ἀξῐοω`, the stem accented on its next-to-last: 4 words.
    Εἰμῐ,
    /// Pattern `ἐπεχω`, the stem accented on its next-to-last: 4 words.
    Ἐπεχω,
    /// Pattern `ἐπεχω`, the stem accented on its syllable 3 from the end: 4 words.
    Ἀντεχω,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on the lemma's last syllable: 4 words.
    Γῡροω,
    /// Pattern `ἐνῑημῐ`, the stem accented on its syllable 3 from the end: 4 words.
    Προειμι,
    /// Pattern `λᾰμβᾰνω`, the stem accented on its next-to-last: 4 words.
    Λᾰμβᾰνω,
    /// Pattern `κᾰθῐστημῐ`, the stem accented on its syllable 3 from the end: 4 words.
    Κᾰθῐστημῐ,
    /// Pattern `ἐχω`, the stem accented on its syllable 4 from the end: 3 words.
    Θεᾰομαι,
    /// Pattern `στειχω`, the stem accented on its syllable 3 from the end: 3 words.
    Ἀρνυμαι,
    /// Pattern `ἀγω`, the stem accented on its syllable 3 from the end: 3 words.
    Αἱρεω,
    /// Pattern `ποιεω`, the stem accented on the lemma's last syllable: 2 words.
    Ὠχρῐω,
    /// Pattern `ἀναιρεω`, the stem accented on its next-to-last: 2 words.
    Διπλοω,
    /// Pattern `ἐπεχω`, the stem accented on its syllable 4 from the end: 2 words.
    Προϊημῐ,
    /// Pattern `ἐπερχομαι`, the stem accented on its next-to-last: 2 words.
    Ἐφεπω,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on its syllable 3 from the end: 2 words.
    Ἀρᾰρῐσκω,
    /// Pattern `ποιεω`, never on the stem: 1 word.
    Ἀλαομαι,
    /// Pattern `ποιεω`, the stem accented on its syllable 4 from the end: 1 word.
    Μωμᾰομαι,
    /// Pattern `προβαλλω`, never on the stem: 1 word.
    Περνημῐ,
    /// Pattern `ῥηγνῡμῐ`, the stem accented on its next-to-last: 1 word.
    Κῐω,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 5 from the end: 1 word.
    Ἐξικνεομαι,
    /// Pattern `στειχω`, the stem accented on its syllable 4 from the end: 1 word.
    Αἰσθᾰνομαι,
    /// Pattern `χεω`, the stem accented on the lemma's last syllable: 1 word.
    Μειδᾰω,
    /// Pattern `ἀγω`, the stem accented on its syllable 4 from the end: 1 word.
    Ἀνερχομαι,
    /// Pattern `ἐπερχομαι`, the stem accented on its syllable 3 from the end: 1 word.
    Κᾰθῑημῐ,
    /// Pattern `ἐνῑημῐ`, the stem accented on its syllable 4 from the end: 1 word.
    Ἐνῑημῐ,
    /// Pattern `δᾰμαζω`, the stem accented on its next-to-last: 1 word.
    Δᾰμαζω,
    /// Pattern `περθω`, the stem accented on its next-to-last: 1 word.
    Περθω,
    /// Pattern `προϊσχω`, the stem accented on its next-to-last: 1 word.
    Προϊσχω,
}

impl AccentClass {
    /// Every class, in order.
    pub const ALL: [AccentClass; 51] = [
        AccentClass::Ἐχω,
        AccentClass::Ποιεω,
        AccentClass::Ἀξῐοω,
        AccentClass::Οἰομαι,
        AccentClass::Προβαλλω,
        AccentClass::Ὁρῐζω,
        AccentClass::Τῐθημῐ,
        AccentClass::Ῥηγνῡμῐ,
        AccentClass::Ἀμβλῡνω,
        AccentClass::Χρᾰομαι,
        AccentClass::Ἡγεομαι,
        AccentClass::Εὐλαβεομαι,
        AccentClass::Ἀναιρεω,
        AccentClass::Στειχω,
        AccentClass::Χεω,
        AccentClass::Λογῐζομαι,
        AccentClass::Μῐμνησκω,
        AccentClass::Ἐπορον,
        AccentClass::Ἀγω,
        AccentClass::Περῐοραω,
        AccentClass::Πᾰσχω,
        AccentClass::Ἐπερχομαι,
        AccentClass::Δει,
        AccentClass::Εἰμῐ,
        AccentClass::Ἐπεχω,
        AccentClass::Ἀντεχω,
        AccentClass::Γῡροω,
        AccentClass::Προειμι,
        AccentClass::Λᾰμβᾰνω,
        AccentClass::Κᾰθῐστημῐ,
        AccentClass::Θεᾰομαι,
        AccentClass::Ἀρνυμαι,
        AccentClass::Αἱρεω,
        AccentClass::Ὠχρῐω,
        AccentClass::Διπλοω,
        AccentClass::Προϊημῐ,
        AccentClass::Ἐφεπω,
        AccentClass::Ἀρᾰρῐσκω,
        AccentClass::Ἀλαομαι,
        AccentClass::Μωμᾰομαι,
        AccentClass::Περνημῐ,
        AccentClass::Κῐω,
        AccentClass::Ἐξικνεομαι,
        AccentClass::Αἰσθᾰνομαι,
        AccentClass::Μειδᾰω,
        AccentClass::Ἀνερχομαι,
        AccentClass::Κᾰθῑημῐ,
        AccentClass::Ἐνῑημῐ,
        AccentClass::Δᾰμαζω,
        AccentClass::Περθω,
        AccentClass::Προϊσχω,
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
pub static CLASSES: [StressClass<'static>; 51] = [
    StressClass {
        name: Cow::Borrowed("ἐχω"),
        pattern: 0, // ἐχω
        vowel: Some(1),
        words: 687,
    },
    StressClass {
        name: Cow::Borrowed("ποιεω"),
        pattern: 1, // ποιεω
        vowel: Some(1),
        words: 268,
    },
    StressClass {
        name: Cow::Borrowed("ἀξῐοω"),
        pattern: 2, // ἀξῐοω
        vowel: Some(2),
        words: 173,
    },
    StressClass {
        name: Cow::Borrowed("οἰομαι"),
        pattern: 0, // ἐχω
        vowel: Some(2),
        words: 133,
    },
    StressClass {
        name: Cow::Borrowed("προβαλλω"),
        pattern: 3, // προβαλλω
        vowel: Some(1),
        words: 130,
    },
    StressClass {
        name: Cow::Borrowed("ὁρῐζω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(1),
        words: 54,
    },
    StressClass {
        name: Cow::Borrowed("τῐθημῐ"),
        pattern: 5, // τῐθημῐ
        vowel: Some(2),
        words: 29,
    },
    StressClass {
        name: Cow::Borrowed("ῥηγνῡμῐ"),
        pattern: 6, // ῥηγνῡμῐ
        vowel: Some(2),
        words: 22,
    },
    StressClass {
        name: Cow::Borrowed("ἀμβλῡνω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(2),
        words: 18,
    },
    StressClass {
        name: Cow::Borrowed("χρᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(2),
        words: 16,
    },
    StressClass {
        name: Cow::Borrowed("ἡγεομαι"),
        pattern: 2, // ἀξῐοω
        vowel: Some(3),
        words: 14,
    },
    StressClass {
        name: Cow::Borrowed("εὐλαβεομαι"),
        pattern: 2, // ἀξῐοω
        vowel: None,
        words: 12,
    },
    StressClass {
        name: Cow::Borrowed("ἀναιρεω"),
        pattern: 7, // ἀναιρεω
        vowel: Some(3),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("στειχω"),
        pattern: 8, // στειχω
        vowel: Some(1),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("χεω"),
        pattern: 10, // χεω
        vowel: Some(1),
        words: 10,
    },
    StressClass {
        name: Cow::Borrowed("λογῐζομαι"),
        pattern: 3, // προβαλλω
        vowel: Some(2),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("μῐμνησκω"),
        pattern: 14, // μῐμνησκω
        vowel: Some(1),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("ἐπορον"),
        pattern: 9, // πᾰσχω
        vowel: Some(2),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("ἀγω"),
        pattern: 11, // ἀγω
        vowel: Some(1),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("περῐοραω"),
        pattern: 7, // ἀναιρεω
        vowel: Some(2),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("πᾰσχω"),
        pattern: 9, // πᾰσχω
        vowel: Some(1),
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("ἐπερχομαι"),
        pattern: 13, // ἐπερχομαι
        vowel: Some(3),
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
        name: Cow::Borrowed("ἐπεχω"),
        pattern: 12, // ἐπεχω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἀντεχω"),
        pattern: 12, // ἐπεχω
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("γῡροω"),
        pattern: 15, // ἀρᾰρῐσκω
        vowel: Some(0),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("προειμι"),
        pattern: 16, // ἐνῑημῐ
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("λᾰμβᾰνω"),
        pattern: 17, // λᾰμβᾰνω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("κᾰθῐστημῐ"),
        pattern: 18, // κᾰθῐστημῐ
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("θεᾰομαι"),
        pattern: 0, // ἐχω
        vowel: Some(3),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ἀρνυμαι"),
        pattern: 8, // στειχω
        vowel: Some(2),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("αἱρεω"),
        pattern: 11, // ἀγω
        vowel: Some(2),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ὠχρῐω"),
        pattern: 1, // ποιεω
        vowel: Some(0),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("διπλοω"),
        pattern: 7, // ἀναιρεω
        vowel: Some(1),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("προϊημῐ"),
        pattern: 12, // ἐπεχω
        vowel: Some(3),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἐφεπω"),
        pattern: 13, // ἐπερχομαι
        vowel: Some(1),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἀρᾰρῐσκω"),
        pattern: 15, // ἀρᾰρῐσκω
        vowel: Some(2),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἀλαομαι"),
        pattern: 1, // ποιεω
        vowel: None,
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μωμᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("περνημῐ"),
        pattern: 3, // προβαλλω
        vowel: None,
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("κῐω"),
        pattern: 6, // ῥηγνῡμῐ
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἐξικνεομαι"),
        pattern: 7, // ἀναιρεω
        vowel: Some(4),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("αἰσθᾰνομαι"),
        pattern: 8, // στειχω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μειδᾰω"),
        pattern: 10, // χεω
        vowel: Some(0),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἀνερχομαι"),
        pattern: 11, // ἀγω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("κᾰθῑημῐ"),
        pattern: 13, // ἐπερχομαι
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἐνῑημῐ"),
        pattern: 16, // ἐνῑημῐ
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("δᾰμαζω"),
        pattern: 19, // δᾰμαζω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("περθω"),
        pattern: 20, // περθω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("προϊσχω"),
        pattern: 21, // προϊσχω
        vowel: Some(1),
        words: 1,
    },
];

use AccentClass::*;

/// Which class a word is of: 47 rules and 958 listed words.
pub const CLASS: Choice<'static, AccentClass> = flexion::choice! {
    rules {
        "" => [Ἐχω 687, Ποιεω 268, Ἀξῐοω 173, Οἰομαι 133, Προβαλλω 130, Ὁρῐζω 54, Τῐθημῐ 29, Ῥηγνῡμῐ 22, Ἀμβλῡνω 18, Χρᾰομαι 16, Ἡγεομαι 14, Εὐλαβεομαι 12, Ἀναιρεω 10, Στειχω 10, Χεω 10, Λογῐζομαι 7, Μῐμνησκω 7, Ἐπορον 6, Ἀγω 6, Περῐοραω 5, Πᾰσχω 5, Ἐπερχομαι 5, Δει 4, Εἰμῐ 4, Ἐπεχω 4, Ἀντεχω 4, Γῡροω 4, Προειμι 4, Λᾰμβᾰνω 4, Κᾰθῐστημῐ 4, Θεᾰομαι 3, Ἀρνυμαι 3, Αἱρεω 3, Ὠχρῐω 2, Διπλοω 2, Προϊημῐ 2, Ἐφεπω 2, Ἀρᾰρῐσκω 2, Ἀλαομαι 1, Μωμᾰομαι 1, Περνημῐ 1, Κῐω 1, Ἐξικνεομαι 1, Αἰσθᾰνομαι 1, Μειδᾰω 1, Ἀνερχομαι 1, Κᾰθῑημῐ 1, Ἐνῑημῐ 1, Δᾰμαζω 1, Περθω 1, Προϊσχω 1],
        "ε" => [Οἰομαι 5],
        "ι" => [Οἰομαι 92, Τῐθημῐ 29, Ῥηγνῡμῐ 22, Χρᾰομαι 16, Ἡγεομαι 14, Εὐλαβεομαι 10, Ἐχω 9, Ἀμβλῡνω 7, Λογῐζομαι 7, Ἐπερχομαι 5, Προειμι 4, Κᾰθῐστημῐ 4, Ἀναιρεω 3, Ἀρνυμαι 3, Ἐπορον 2, Εἰμῐ 2, Προϊημῐ 2, Ἀξῐοω 1, Περῐοραω 1, Δει 1, Θεᾰομαι 1, Ἀρᾰρῐσκω 1, Ἀλαομαι 1, Μωμᾰομαι 1, Περνημῐ 1, Ἐξικνεομαι 1, Αἰσθᾰνομαι 1, Ἀνερχομαι 1, Κᾰθῑημῐ 1, Ἐνῑημῐ 1],
        "αι" => [Οἰομαι 87, Ἡγεομαι 14, Χρᾰομαι 12, Εὐλαβεομαι 10, Τῐθημῐ 6, Ἀμβλῡνω 6, Ἐχω 5, Λογῐζομαι 5, Ἐπερχομαι 4, Ἀναιρεω 3, Ἀρνυμαι 3, Ἐπορον 2, Περῐοραω 1, Θεᾰομαι 1, Ἀρᾰρῐσκω 1, Ἀλαομαι 1, Μωμᾰομαι 1, Ἐξικνεομαι 1, Αἰσθᾰνομαι 1, Ἀνερχομαι 1],
        "αμαι" => [Τῐθημῐ 4, Οἰομαι 1],
        "δομαι" => [Οἰομαι 9],
        "εομαι" => [Ἡγεομαι 8, Χρᾰομαι 5, Εὐλαβεομαι 4, Ἀναιρεω 2, Οἰομαι 1, Ἀρᾰρῐσκω 1, Ἐξικνεομαι 1],
        "ζομαι" => [Οἰομαι 16, Λογῐζομαι 2, Ἀρνυμαι 1],
        "λομαι" => [Οἰομαι 4, Ἀμβλῡνω 3],
        "σομαι" => [Οἰομαι 9],
        "ρχομαι" => [Ἐπερχομαι 4, Οἰομαι 1, Εὐλαβεομαι 1, Ἐπορον 1, Ἀνερχομαι 1],
        "μι" => [Τῐθημῐ 23, Ῥηγνῡμῐ 22, Χρᾰομαι 4, Προειμι 4, Κᾰθῐστημῐ 4, Οἰομαι 3, Ἐχω 2, Λογῐζομαι 2, Εἰμῐ 2, Προϊημῐ 2, Ἀξῐοω 1, Ἀμβλῡνω 1, Ἐπερχομαι 1, Περνημῐ 1, Κᾰθῑημῐ 1, Ἐνῑημῐ 1],
        "τημι" => [Τῐθημῐ 12, Κᾰθῐστημῐ 4, Ῥηγνῡμῐ 1],
        "ιμι" => [Χρᾰομαι 4, Προειμι 4, Τῐθημῐ 3, Ἐχω 1, Οἰομαι 1, Εἰμῐ 1],
        "υμι" => [Ῥηγνῡμῐ 21, Λογῐζομαι 2, Οἰομαι 1, Ἀμβλῡνω 1],
        "οι" => [Ἐχω 2],
        "ν" => [Οἰομαι 16, Στειχω 3, Ἐπορον 3, Πᾰσχω 2],
        "ω" => [Ἐχω 673, Ποιεω 268, Ἀξῐοω 172, Προβαλλω 130, Ὁρῐζω 54, Οἰομαι 18, Ἀμβλῡνω 11, Χεω 10, Ἀναιρεω 7, Στειχω 7, Μῐμνησκω 7, Ἀγω 6, Περῐοραω 4, Ἐπεχω 4, Ἀντεχω 4, Γῡροω 4, Λᾰμβᾰνω 4, Πᾰσχω 3, Δει 3, Αἱρεω 3, Εἰμῐ 2, Ὠχρῐω 2, Διπλοω 2, Ἐφεπω 2, Εὐλαβεομαι 1, Ἐπορον 1, Ἀρᾰρῐσκω 1, Κῐω 1, Μειδᾰω 1, Δᾰμαζω 1, Περθω 1, Προϊσχω 1],
        "αω" => [Ποιεω 56, Ἀξῐοω 31, Ἐχω 17, Περῐοραω 3, Λᾰμβᾰνω 2, Οἰομαι 1, Διπλοω 1, Ἐφεπω 1, Μειδᾰω 1],
        "οραω" => [Περῐοραω 3, Λᾰμβᾰνω 2, Ἀξῐοω 1, Ἐφεπω 1],
        "φαω" => [Ἐχω 3],
        "βω" => [Ἐχω 11],
        "γω" => [Ἐχω 25, Ἀγω 3, Προβαλλω 1, Στειχω 1, Ἐπεχω 1],
        "δω" => [Ἐχω 18, Μῐμνησκω 1],
        "εω" => [Ποιεω 160, Ἀξῐοω 113, Ἐχω 28, Χεω 9, Ἀναιρεω 7, Προβαλλω 5, Γῡροω 2, Οἰομαι 1, Περῐοραω 1, Αἱρεω 1],
        "ιρεω" => [Ἀναιρεω 7, Ἀξῐοω 1, Αἱρεω 1],
        "ζω" => [Ἐχω 128, Προβαλλω 98, Ὁρῐζω 8, Εἰμῐ 2, Ὠχρῐω 1, Δᾰμαζω 1],
        "αζω" => [Ἐχω 78, Ὁρῐζω 4, Εἰμῐ 1, Δᾰμαζω 1],
        "ιζω" => [Προβαλλω 97, Ἐχω 34, Ὁρῐζω 3],
        "υζω" => [Ἐχω 8],
        "θω" => [Ἐχω 17, Οἰομαι 1, Στειχω 1, Περθω 1],
        "ιω" => [Ἐχω 23, Προβαλλω 1, Ὁρῐζω 1, Ὠχρῐω 1, Κῐω 1],
        "κω" => [Ἐχω 31, Ὁρῐζω 6, Μῐμνησκω 4, Δει 1, Λᾰμβᾰνω 1, Ἀρᾰρῐσκω 1],
        "λω" => [Ἐχω 20, Προβαλλω 7],
        "νω" => [Ἐχω 41, Ὁρῐζω 35, Ἀμβλῡνω 11, Προβαλλω 8, Οἰομαι 7, Ἀγω 2, Αἱρεω 2, Μῐμνησκω 1, Ἐπορον 1, Δει 1, Λᾰμβᾰνω 1],
        "ανω" => [Ἐχω 17, Αἱρεω 2, Μῐμνησκω 1, Ἀγω 1, Λᾰμβᾰνω 1],
        "οω" => [Ποιεω 52, Ἀξῐοω 28, Ἐχω 9, Γῡροω 2, Οἰομαι 1, Εὐλαβεομαι 1, Χεω 1, Διπλοω 1],
        "πω" => [Ἐχω 20, Στειχω 2, Ἐφεπω 1],
        "ρω" => [Ἐχω 21, Προβαλλω 7, Ὁρῐζω 3],
        "σω" => [Ἐχω 48, Στειχω 2, Μῐμνησκω 1],
        "τω" => [Ἐχω 48, Οἰομαι 3, Προβαλλω 1, Ὁρῐζω 1, Ἀγω 1, Ἀντεχω 1],
        "υω" => [Ἐχω 128, Οἰομαι 4, Πᾰσχω 1],
        "ευω" => [Ἐχω 82],
        "λυω" => [Ἐχω 4, Οἰομαι 4, Πᾰσχω 1],
        "φω" => [Ἐχω 15],
        "χω" => [Ἐχω 16, Ἐπεχω 3, Ἀντεχω 3, Πᾰσχω 2, Προβαλλω 1, Στειχω 1, Προϊσχω 1],
        "τεχω" => [Ἀντεχω 3],
    }
    listed {
        Ἐχω => [
            "αγρεω", "αδω", "αειδω", "αειρω", "αεξω", "αθανατιζω", "αθροιζω", "αισσω", "αιτεω",
            "αιτιζω", "αιχμαζω", "ακοντιζω", "ακουω", "αλεγω", "αλειφω", "αλεξω", "αλιζω", "αλφανω",
            "αμαρτανω", "αμειβω", "αμφικαλυπτω", "αναγκαζω", "αναισσω", "ανδανω", "ανυω", "απαγχω",
            "απτω", "αρδω", "αρεσκω", "αριθμεω", "αρμοζω", "αροω", "αρχω", "αστραπτω", "ατιταλλω",
            "αυξανω", "αυω", "βαπτιζω", "βασταζω", "βδεω", "βιβαζω", "βινεω", "βινητιαω", "βλαπτω",
            "βλαστανω", "βλεπω", "βλιττω", "βλυζω", "βρασσω", "βρεχω", "βρυαζω", "βρυκω", "βρυχω",
            "γαμιζω", "γαναω", "γανυμαι", "γηρασκω", "γιγνομαι", "γλυφω", "γναμπτω", "γοαω",
            "γρυλιζω", "δαιζω", "δαρθανω", "δειγματιζω", "δειδω", "δεμω", "δηιοω", "δηοω",
            "διαιταω", "διδασκω", "διδρασκω", "δοξαζω", "δραπετευω", "δυπτω", "δυω", "εγκαταλεγω",
            "εδω", "εθελω", "εικαζω", "εικω", "ειλω", "ειμι", "ειρω", "εισακουω", "εκγαμιζω",
            "εκδιωκω", "εκδυω", "εκκρυπτω", "εκλεγω", "εκφερω", "ελαυνω", "ελεγχω", "ελελιζω",
            "ελκυω", "ελπω", "εναριζω", "ενδυω", "εντυγχανω", "ενυπνιαζω", "εξαγρεω", "εξαιρω",
            "εξεταζω", "εορταζω", "ερδω", "ερειδω", "ερειπω", "ερπυζω", "ερπω", "ερυθραινω",
            "ερυκω", "ερυω", "εσθιω", "ευδω", "εφανδανω", "εχω", "εψω", "ζωοποιεω", "ηδυνω", "ηκω",
            "θαλλω", "θαπτω", "θαρρεω", "θιγγανω", "θναισκω", "θρασσω", "θραυω", "θυω", "θωαδδω",
            "θωαω", "θωεω", "ιαλλω", "ιζω", "ικω", "ιναω", "ιουδαιζω", "ιχαναω", "ιχθυαω",
            "καθημαι", "καιω", "κακοω", "καλεω", "καλυπτω", "καμμυω", "καμπτω", "καπτω", "καταλεγω",
            "καταμυω", "καταργεω", "καταφρονεω", "κατειργω", "κατοικεω", "κατοικοφθορεω", "κεαζω",
            "κειμαι", "κελλω", "κευθω", "κηδω", "κλαζω", "κλειδοω", "κλεπτω", "κναπτω", "κνιζω",
            "κονιω", "κοπιαω", "κορυσσω", "κραζω", "κρατευω", "κρητιζω", "κρουω", "κτιζω",
            "κυλινδω", "κωκυω", "λαγαιω", "λαγχανω", "λαθω", "λαιφασσω", "λαμπω", "λασκω",
            "λατρειω", "λαφυσσω", "λαχαινω", "λεγω", "λιζω", "λιμαινω", "λουω", "λυζω", "λυπεω",
            "μανθανω", "μαρμαιρω", "μαστιζω", "μεθυσκω", "μειλισσω", "μελεταω", "μελπω", "μελω",
            "μενω", "μηδιζω", "μηχανορραφεω", "μυκτηριζω", "μωλεω", "ναιω", "νασσω", "νηστευω",
            "νιζω", "νοσοκομεω", "νουθετεω", "ξεω", "ξυγκινδυνευω", "ξυμφερω", "ξυναδικεω",
            "ξυσκοταζω", "ξυσσωζω", "ξυστρατευω", "ολισθανω", "ονομαζω", "ορυσσω", "παγιδευω",
            "παρουσιαζω", "πατασσω", "πεδαω", "πειθω", "πειρω", "πεκω", "πεπνυμαι", "περιθαλπω",
            "περικλειω", "πεσσω", "πιαζω", "πιεζω", "πλαζω", "πλεκω", "πληθω", "πλησιαζω", "πλησσω",
            "πλωω", "πνιγω", "ποθεω", "πραδδω", "πρασσω", "πραττω", "πρηθω", "προυφειλω", "πτησσω",
            "πτισσω", "πτοεω", "πτυσσω", "πτυω", "πωλεω", "ραπτω", "ρεζω", "ρεμβω", "ρεπω",
            "ριπταζω", "ριπτω", "ρωμαιζω", "σαβαζω", "σαιρω", "σαμαινω", "σαττω", "σευω", "σηθω",
            "σηκοω", "σημειοω", "σηπω", "σιζω", "σκανδαλιζω", "σκαπτω", "σκηπτω", "σκυλευω",
            "σκυλλω", "σμηχω", "σπενδω", "σπερχω", "σπιζω", "σταθμαω", "στεργω", "στεφω",
            "στιγματιζω", "στιζω", "στιλβω", "στραβιζω", "στρεφω", "στρωματιζω", "συμβουλευω",
            "συνθραυω", "σφιγγω", "σφυζω", "σχαζω", "σχεδιαζω", "ταρβεω", "ταρχυω", "τευχω", "τηκω",
            "τινασσω", "τινω", "τρεφω", "τρεω", "τριβω", "τριζω", "τρυγαω", "τρυφαω", "τρυω",
            "τυγχανω", "τυμβευω", "τυπτω", "τυφω", "υπονοεω", "υω", "φαινω", "φαρω", "φαω", "φερβω",
            "φερω", "φημι", "φθανω", "φλεω", "φοινικιζω", "φρασσω", "φρισσω", "φυλασσω", "φυρω",
            "φυω", "χαιρω", "χαλαω", "χανδανω", "χαοω", "χατιζω", "χολοω", "χρησιμευω", "ψαλλω",
            "ψυχω",
        ],
        Ποιεω => [
            "βιοω", "βοαω", "γηθεω", "γυμνοω", "δεω", "διακονεω", "διψαω", "δουπεω", "εκλυτροω",
            "ενδεω", "ζωογονεω", "καναχεω", "κινεω", "κλαω", "κναω", "κομαω", "κοσμεω", "κρατεω",
            "κτυπεω", "λαρκοφορεω", "λουτιαω", "μηχαναω", "μισεω", "μοσχοποιεω", "ναω", "νεαω",
            "νεικεω", "νεω", "ξυνναυμαχεω", "ουρεω", "παιδεραστεω", "παταγεω", "πειναω", "πονεω",
            "ριγεω", "σμαραγεω", "σμαω", "σπαω", "συμμαχεω", "συνδεω", "συνναυμαχεω", "τελεοδρομεω",
            "τελευταω", "τραγωδεω", "φορεω", "φωνομαχεω", "χαριτοω", "χοω",
        ],
        Ἀξῐοω => [
            "αγαθοποιεω", "αγαλλιαω", "αγανακτεω", "αγαπαω", "αγκυλοω", "αγνοεω", "αγορανομεω",
            "αγραυλεω", "αγρυπνεω", "αδελφοκτονεω", "αδηλοω", "αδημονεω", "αδικεω", "αθετεω",
            "αθυμεω", "αινεω", "αισχοω", "αισχρουργεω", "αιχμαλοω", "ακηδεω", "ακολουθεω", "ακοναω",
            "ακριβοω", "ακριτομυθεω", "αλγεω", "αλεω", "αλθεω", "αλισγεω", "αλλοιοω", "αλλοτριοω",
            "αμαυροω", "αμαω", "αμελεω", "αμνηστεω", "αμορβεω", "ανθεω", "ανταω", "αντλεω", "αξιοω",
            "αοσσεω", "απαξιοω", "απειλεω", "απελευθεροω", "απλοω", "απορεω", "αποστατεω", "αργεω",
            "αρκεω", "αρρητοποιεω", "αρρητουργεω", "αρταω", "ασαω", "ασθενεω", "ασκεω", "ασυνετεω",
            "ασχαλαω", "ασχολεω", "ατεχνεω", "ατυχεω", "αυδαω", "αυθεντεω", "αυλεω", "γεωμετρεω",
            "γλαγαω", "γλωττοδεψεω", "γλωττοποιεω", "δοκεω", "εαω", "εγκαλεω", "ειλεω", "εκκαλεω",
            "ελασσοω", "ελαω", "ελεεω", "ελευθεροω", "εμεω", "εμπιμπρημι", "εμπολαω", "εξυπηρετεω",
            "επαινεω", "επαλθεω", "εραω", "ερευναω", "ερημοω", "ερωταω", "εστιαω", "ετεροζυγεω",
            "ευδοκεω", "ευθενεω", "ευθηνεω", "ευλογεω", "ευμενεω", "ευναω", "ευτυχεω", "ευχαριστεω",
            "εφοραω", "ηβαω", "ηθεω", "ηθολογεω", "ηλοω", "ηρεμεω", "ηχεω", "ιδροω", "ινεω",
            "ισοθεοω", "ισορροπεω", "ιστορεω", "ιχθυολογεω", "καταπετροω", "κολοβοω", "κομεω",
            "κορεω", "κραδαω", "κυβισταω", "μικρογραφεω", "μοναρχεω", "νεκραγωγεω", "ξενοκτονεω",
            "οδηγεω", "οιδεω", "οικειοω", "οικεω", "οικοδεσποτεω", "οικοδομεω", "οικονομεω",
            "οικοφθορεω", "οκνεω", "ολιγαρχεω", "ολιγοψυχεω", "ομαρτεω", "ομιλεω", "ομοιοω",
            "ομολογεω", "οπταω", "οργαω", "ορθοω", "ορμαω", "ορμεω", "ορρωδεω", "ορυζοτροφεω",
            "ουταω", "οχεω", "οχλεω", "οψωνεω", "πανηγυριαρχεω", "παραινεω", "πεκτεω", "προαπανταω",
            "προκαλεω", "σαοω", "σειρεω", "σκιαω", "σοεω", "σπαταλαω", "σταυροω", "τειχομαχεω",
            "τελειοω", "τημελεω", "τηταω", "τραπεω", "υλακτεω", "υμνεω", "υπερνικαω", "υπνοω",
            "υστερεω", "υψοω", "χραισμεω", "χρεωστεω", "ψιλογραφεω", "ψιλοποιεω", "ωθεω",
            "ωμοθετεω", "ωφελεω",
        ],
        Οἰομαι => [
            "ααω", "αγωνιζομαι", "αιδομαι", "αινισσομαι", "αιτιαομαι", "αλισκομαι", "αλυω",
            "αναπτω", "ασπαζομαι", "αχθομαι", "βαμβαινω", "βλεμεαινω", "βουλομαι", "γεγενησθω",
            "δειλομαι", "δερκομαι", "διαπυνθανομαι", "διδωμι", "δυναμαι", "εξαναλυω", "επαλθαινω",
            "επαναλυω", "επαπολυω", "επομαι", "εργαζομαι", "ερευγομαι", "ερχομαι", "ευχομαι",
            "ηδομαι", "ιαινω", "ιθυνω", "ιλασκομαι", "καθαπτω", "καινυμαι", "κελομαι", "κταομαι",
            "ληζομαι", "λιαζομαι", "λισσομαι", "μαντευομαι", "μαστιγοω", "μειρομαι", "μηδομαι",
            "νεομαι", "νισσομαι", "ξυνεπομαι", "οδυσσομαι", "οιομαι", "οιχομαι", "ολλυμι", "ομαδεω",
            "ορμαινω", "οσφραινομαι", "περδομαι", "πετομαι", "πλισσομαι", "πυνθανομαι", "σεβομαι",
            "σκεπτομαι", "σκυδμαινω", "στοχαζομαι", "τεθνηκετω", "τεθνηκοιη", "τεθνηκοιησ",
            "τεθνηκοιμι", "τερσομαι", "φθεγγομαι", "χαζομαι",
        ],
        Προβαλλω => [
            "αγγελλω", "αγειρω", "αθροιζω", "απαγχονιζω", "αττικιζω", "αφανιζω", "αφοριζω", "βαλλω",
            "γαμεω", "δερω", "εγειρω", "εθιζω", "ελληνιζω", "ελπιζω", "ερεθιζω", "ευαγγελιζω",
            "ευρυνω", "καθιζω", "καπνιζω", "κειρω", "κλαιω", "κλινω", "κρατυνω", "κρινω", "κτεινω",
            "κυπτω", "λεγω", "μακαριζω", "μεριζω", "νεμω", "νεω", "ξυμμενω", "ομφυνω", "οπλιζω",
            "περιτειχιζω", "περιτρεχω", "πνεω", "ποδιζω", "πραυνω", "προβαλλω", "ραντιζω", "ραπιζω",
            "σκελλω", "σολοικιζω", "σπειρω", "στελλω", "στερεω", "στηριζω", "συρω", "τελεω",
            "τελλω", "τιλλω", "φθειρω", "χεζω",
        ],
        Ὁρῐζω => [
            "αγοραζω", "αιρω", "βαθυνω", "βαρυνω", "βλωσκω", "βραδυνω", "γιγνωσκω", "ειρω",
            "εκτεινω", "ετοιμαζω", "θεινω", "θνησκω", "θρωσκω", "καθαιρω", "καινω", "καμνω",
            "καταθνησκω", "κερδαινω", "κραινω", "λεπτυνω", "λευκαινω", "μαραινω", "μελαινω",
            "μηκυνω", "μηνιω", "μιαινω", "μολυνω", "μωραινω", "ξηραινω", "οριζω", "παχυνω",
            "πελαζω", "περαινω", "πημαινω", "πιαινω", "πινω", "πιπτω", "πλατυνω", "πληθυνω",
            "πλυνω", "ποιμαινω", "πορσυνω", "ραινω", "ροδιζω", "ρυπαινω", "σημαινω", "σκιαζω",
            "σωζω", "τεινω", "τεμνω", "χαλεπαινω", "χαριζω", "χασκω", "χλιαινω",
        ],
        Τῐθημῐ => [
            "αγαμαι", "αμφιστημι", "ανθιστημι", "απανιστημι", "απειμι", "αφιστημι", "δαμνημι",
            "εγκαθιστημι", "εκτιθημι", "επειμι", "εραμαι", "ιημι", "ιστημι", "ξυγκειμαι",
            "ξυνιστημι", "ονινημι", "παριστημι", "περιιστημι", "πιμπλημι", "πιμπρημι", "προειμι",
            "προιστημι", "προκειμαι", "σκιδνημι", "τιθημι", "υφιστημι",
        ],
        Ῥηγνῡμῐ => [
            "δεικνυμι", "διιστημι", "εμπηγνυμι", "εννυμι", "κεραννυμι", "κορεννυμι", "κρεμαννυμι",
            "μιγνυμι", "ξυρρηγνυμι", "ορνυμι", "πεταννυμι", "πηγνυμι", "ρηγνυμι", "σβεννυμι",
            "στρωννυμι",
        ],
        Ἀμβλῡνω => [
            "αισχυνω", "αλθαινω", "αλλομαι", "αμβλυνω", "αμυνω", "εριδαινω", "ευφραινω",
            "εφαλλομαι", "μαινομαι", "μεθαλλομαι", "ονομαινω", "οξυνω", "σκεδαννυμι", "τεκμαιρομαι",
            "τεκταινομαι", "υγιαινω", "υδραινω", "υφαινω",
        ],
        Χρᾰομαι => [
            "απειμι", "δηλεομαι", "δημοκρατεομαι", "διηγεομαι", "εξειμι", "επειμι", "λαχνοομαι",
            "λουτροομαι", "μηχαναομαι", "μιμεομαι", "μωκαομαι", "περιειμι", "πλουτοκρατεομαι",
            "τεχναομαι", "χειροομαι", "χραομαι",
        ],
        Ἡγεομαι => [
            "αιδεομαι", "ακροαομαι", "αραομαι", "δατεομαι", "εναντιοομαι", "ησσαομαι", "ιαομαι",
            "μασαομαι", "πατεομαι",
        ],
        Εὐλαβεομαι => [
            "αλεομαι", "αμηχανοποιεομαι", "διπλασιοομαι", "ευλαβεομαι", "θρεομαι", "κατερχομαι",
            "μηκαομαι", "μναομαι", "οικειοομαι", "στραγγαλοομαι", "χαλαροω", "χρη",
        ],
        Ἀναιρεω => [
            "αναιρεω", "αφαιρεω", "αφικνεομαι", "διαιρεω", "εξαιρεω", "ικνεομαι", "καθαιρεω",
            "μυκαομαι", "ξυναιρεω", "υφαιρεω",
        ],
        Στειχω => [
            "ειδον", "ειπον", "ελλειπω", "θωρησσω", "κεκαδον", "λειπω", "ληθω", "στειχω", "ταρασσω",
            "τρωγω",
        ],
        Χεω => [
            "δεω", "εκχεω", "ζεω", "θεω", "κοινοω", "πλεω", "ποδοκτυπεω", "ρεω", "φυλακεω", "χεω",
        ],
        Λογῐζομαι => [
            "δεχομαι", "λογιζομαι", "ολοφυρομαι", "ομνυμι", "στορνυμι", "συμμαχομαι", "χαριζομαι",
        ],
        Μῐμνησκω => [
            "αμερδω", "αφυσσω", "βιβρωσκω", "λανθανω", "μιμνησκω", "πιπρασκω", "τιτρωσκω",
        ],
        Ἐπορον => [
            "εισαναβαινω", "επανερχομαι", "επεφνον", "επορον", "εφαγον", "πταρνυμαι",
        ],
        Ἀγω => [
            "αγω", "δακνω", "εεργω", "εισαγω", "οιδανω", "τικτω",
        ],
        Περῐοραω => [
            "δεξιοομαι", "καθοραω", "περιοραω", "περισκοπεω", "προοραω",
        ],
        Πᾰσχω => [
            "δικειν", "ηλθον", "κλυω", "πασχω", "τρεχω",
        ],
        Ἐπερχομαι => [
            "απερχομαι", "επερχομαι", "εφιημι", "ξυνερχομαι", "προερχομαι",
        ],
        Δει => [
            "γινωσκω", "δει", "δηω", "πυρσαινω",
        ],
        Εἰμῐ => [
            "αναζω", "αποζω", "ειμι", "ημι",
        ],
        Ἐπεχω => [
            "απεχω", "επεχω", "περιεχω", "προαγω",
        ],
        Ἀντεχω => [
            "αντεχω", "εξαπτω",
        ],
        Γῡροω => [
            "γυροω", "καλλιγραφεω", "λακωνομανεω", "πυροω",
        ],
        Προειμι => [
            "κατειμι", "παρειμι", "περιειμι", "προειμι",
        ],
        Λᾰμβᾰνω => [
            "ευρισκω", "λαμβανω", "οραω", "παροραω",
        ],
        Κᾰθῐστημῐ => [
            "ενιστημι", "εξιστημι", "εφιστημι", "καθιστημι",
        ],
        Θεᾰομαι => [
            "γεγενημεθα", "γεγενησο", "θεαομαι",
        ],
        Ἀρνυμαι => [
            "αρνυμαι", "εζομαι", "ερομαι",
        ],
        Αἱρεω => [
            "αιρεω", "ξυλλαμβανω", "προκαταλαμβανω",
        ],
        Ὠχρῐω => [
            "ζω", "ωχριω",
        ],
        Διπλοω => [
            "διπλοω", "δραω",
        ],
        Προϊημῐ => [
            "ξυνιημι", "προιημι",
        ],
        Ἐφεπω => [
            "ενοραω", "εφεπω",
        ],
        Ἀρᾰρῐσκω => [
            "αραρισκω", "ωνεομαι",
        ],
        Ἀλαομαι => [
            "αλαομαι",
        ],
        Μωμᾰομαι => [
            "μωμαομαι",
        ],
        Περνημῐ => [
            "περνημι",
        ],
        Κῐω => [
            "κιω",
        ],
        Ἐξικνεομαι => [
            "εξικνεομαι",
        ],
        Αἰσθᾰνομαι => [
            "αισθανομαι",
        ],
        Μειδᾰω => [
            "μειδαω",
        ],
        Ἀνερχομαι => [
            "ανερχομαι",
        ],
        Κᾰθῑημῐ => [
            "καθιημι",
        ],
        Ἐνῑημῐ => [
            "ενιημι",
        ],
        Δᾰμαζω => [
            "δαμαζω",
        ],
        Περθω => [
            "περθω",
        ],
        Προϊσχω => [
            "προισχω",
        ],
    }
};

/// Per conjugation, the cells whose ending takes the circumflex when accented on
/// its last syllable (`θεοῦ`).
pub static CIRCUMFLEX: [Cow<'static, [u16]>; 226] = [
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
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λεγομαι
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πειρᾰζω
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
    ]), // Στᾰζω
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
    ]), // Ποικιλλω
    Cow::Borrowed(&[]), // Ᾰφερω
    Cow::Borrowed(&[
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
    ]), // Δαμνημῐ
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
    ]), // Νῑκαω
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
    ]), // Ὀρχεομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Πεμπω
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
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Χᾰλεπτω
    Cow::Borrowed(&[]), // Θωᾰω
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
        PARTICIPLE_FUT_ACT,
    ]), // Σειω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ρρεω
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
    Cow::Borrowed(&[]), // Δῐωκω
    Cow::Borrowed(&[
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Εὐλογεω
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
    ]), // Σημαινω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σκᾰνδᾰλῐζω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζευγνῡμῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζωννῡμῐ
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Σῑνομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Αἰθω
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
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λῡω
    Cow::Borrowed(&[
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ὁμᾰρτεω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σπευδω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Μνημονευω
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
    Cow::Borrowed(&[]), // Βδᾰλλω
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
    ]), // Ἐνᾰντῐοομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πλᾰσσω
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
        PARTICIPLE_PRES_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Ναιρεω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπερχομαι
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
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        PERFECT_SUBJ_ACT_1_SG,
        PERFECT_SUBJ_ACT_2_SG,
        PERFECT_SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
    ]), // Ἀνῐστημῐ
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
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Τελλω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀλῠω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Εἰρω
    Cow::Borrowed(&[]), // Φειδομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πληττω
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
    ]), // Λοιπογρᾰφεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θρῠπτω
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
    ]), // Νῑημῐ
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
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Δαινῡμῐ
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Λᾰγοθηρεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βῐᾰζομαι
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
    ]), // Βδεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Τρεπω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Ῐλᾰμβᾰνω
    Cow::Borrowed(&[]), // Εἰμῐ
    Cow::Borrowed(&[]), // Σειμι
    Cow::Borrowed(&[]), // Κορινθιαζομαι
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
    ]), // Ξηραινω
    Cow::Borrowed(&[]), // Ᾰκᾰλεω
    Cow::Borrowed(&[
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βαινω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κοπτω
    Cow::Borrowed(&[]), // Λειβω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σκηπτω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κτῐζω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_AOR_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Σταθμαω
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
    ]), // Ἐκκᾰλεω
    Cow::Borrowed(&[]), // Μαχομαι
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
    ]), // Ἐνῐστημῐ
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κολᾰπτω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἰαινω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Γρᾰφω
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
    ]), // Ἐπαινεω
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
    Cow::Borrowed(&[SUBJ_MID_2_SG, SUBJ_PASS_2_SG]), // Μᾰρνᾰμαι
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
    Cow::Borrowed(&[]), // Γκειμαι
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
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Προορῐζω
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
    ]), // Θῡμῐαω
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
    Cow::Borrowed(&[]), // Ῐκᾰλεω
    Cow::Borrowed(&[
        IND_ACT_2_SG,
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        IMPERFECT_ACT_1_SG,
        IMPERFECT_ACT_3_SG,
    ]), // Περιειμι
    Cow::Borrowed(&[]), // Ερεω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Φᾰρμᾰσσω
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
    Cow::Borrowed(&[]), // Επῐλῡω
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
    Cow::Borrowed(&[]), // Ὀτρῡνω
    Cow::Borrowed(&[]), // Ἡκω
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
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Σῠμμᾰχομαι
    Cow::Borrowed(&[]), // Κᾰθημαι
    Cow::Borrowed(&[SUBJ_ACT_3_SG]), // Χρη
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἠλθον
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Ἀρνυμαι
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπεφνον
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Πεπνῡμαι
    Cow::Borrowed(&[]), // Περνημῐ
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
    ]), // Ἀρῐθμεω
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
    ]), // Μηχᾰνορρᾰφεω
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
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Χᾰριζω
    Cow::Borrowed(&[]), // Τελεθω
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
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπᾰνερχομαι
    Cow::Borrowed(&[SUBJ_MID_2_SG, SUBJ_PASS_2_SG]), // Κιδνᾰμαι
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
    Cow::Borrowed(&[]), // Μᾰστῐγοω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βᾰρβᾰροομαι
    Cow::Borrowed(&[]), // Ᾰχρονῐζομαι
    Cow::Borrowed(&[]), // Εκῑᾰθον
    Cow::Borrowed(&[]), // Ῐστᾰμαι
    Cow::Borrowed(&[]), // Ᾰκλαω
    Cow::Borrowed(&[]), // Ιστεω
    Cow::Borrowed(&[]), // Εισκᾰτοικεω
    Cow::Borrowed(&[]), // Ᾰβοαω
    Cow::Borrowed(&[]), // Ισκεπτομαι
    Cow::Borrowed(&[]), // Δειδῐᾰ
    Cow::Borrowed(&[]), // Λανθανομαι
    Cow::Borrowed(&[]), // Τρᾰπω
    Cow::Borrowed(&[]), // Ασκηνοω
    Cow::Borrowed(&[]), // Ᾰποκρῑνομαι
    Cow::Borrowed(&[]), // Ιμιμνησκομαι
];

/// The cells whose final `-αι`, `-οι` counts as long.
pub static LONG_FINALS: [u16; 5] = [
    OPT_ACT_3_SG,
    FUTURE_OPT_ACT_3_SG,
    AORIST_OPT_ACT_3_SG,
    PERFECT_OPT_ACT_3_SG,
    FUTURE_PERFECT_OPT_ACT_3_SG,
];
