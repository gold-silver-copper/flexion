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
pub static PATTERNS: [AccentPattern<'static>; 24] = [
    // 0, `ἐχω`: 812 words.
    pattern!("ἐχω", 812;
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
    infinitive_aor: NextToLast, Recessive, NextToLast;
    infinitive_perf: NextToLast, NextToLast, NextToLast;
    infinitive_futp: Stem, Stem, Stem;
    participle_pres: Stem, Recessive, Recessive;
    participle_fut: NextToLast, Recessive, Recessive;
    participle_aor: Stem, Recessive, Last;
    participle_perf: Last, NextToLast, NextToLast;
    participle_futp: Stem, Stem, Stem;
    ),
    // 1, `ποιεω`: 281 words. Like 0 (`ἐχω`), except in 13 cells.
    pattern!("ποιεω", 281, like 0;
    imperfect_act_1: _, _, Ending;
    imperfect_act_2: _, Ending, Ending;
    imperfect_mid_2: Ending, Ending, Ending;
    imperfect_mid_3: Ending, _, Ending;
    imperfect_pass_2: Ending, Ending, Ending;
    imperfect_pass_3: Ending, _, Ending;
    ),
    // 2, `ἀξῐοω`: 199 words. Like 1 (`ποιεω`), except in 70 cells.
    pattern!("ἀξῐοω", 199, like 1;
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
    // 3, `καθιζω`: 137 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("καθιζω", 137, like 0;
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
    // 4, `ὁρῐζω`: 70 words. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("ὁρῐζω", 70, like 0;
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
    // 5, `ῥηγνῡμῐ`: 25 words. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("ῥηγνῡμῐ", 25, like 0;
    infinitive_pres: NextToLast, _, _;
    participle_pres: Ending, _, _;
    ),
    // 6, `στειχω`: 25 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("στειχω", 25, like 0;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: Ending, Ending, _;
    participle_aor: Ending, _, _;
    ),
    // 7, `ἀνῐστημῐ`: 24 words. Like 5 (`ῥηγνῡμῐ`), except in 27 cells.
    pattern!("ἀνῐστημῐ", 24, like 5;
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
    ),
    // 8, `ἀναιρεω`: 13 words. Like 0 (`ἐχω`), except in 91 cells.
    pattern!("ἀναιρεω", 13, like 0;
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
    // 9, `χεω`: 8 words. Like 0 (`ἐχω`), except in 9 cells.
    pattern!("χεω", 8, like 0;
    present_imperative_act_2: Stem, _, _;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: _, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, _;
    imperfect_pass_2: _, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, _;
    ),
    // 10, `ἀγω`: 8 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("ἀγω", 8, like 0;
    aorist_imperative_mid_2: Last, _, _;
    infinitive_aor: Last, NextToLast, _;
    participle_aor: Last, _, _;
    ),
    // 11, `τῐθημῐ`: 8 words. Like 7 (`ἀνῐστημῐ`), except in 11 cells.
    pattern!("τῐθημῐ", 8, like 7;
    ind_act_3: _, _, Stem;
    opt_mid_2: Ending, Ending, Ending;
    opt_mid_3: Ending, _, Ending;
    opt_pass_2: Ending, Ending, Ending;
    opt_pass_3: Ending, _, Ending;
    ),
    // 12, `μῡκᾰομαι`: 8 words. Like 2 (`ἀξῐοω`), except in 13 cells.
    pattern!("μῡκᾰομαι", 8, like 2;
    imperfect_act_1: _, _, NextToLast;
    imperfect_act_2: _, NextToLast, NextToLast;
    imperfect_mid_2: Stem, NextToLast, NextToLast;
    imperfect_mid_3: NextToLast, _, NextToLast;
    imperfect_pass_2: Stem, NextToLast, NextToLast;
    imperfect_pass_3: NextToLast, _, NextToLast;
    ),
    // 13, `ἀρᾰρῐσκω`: 7 words. Like 12 (`μῡκᾰομαι`), except in 26 cells.
    pattern!("ἀρᾰρῐσκω", 7, like 12;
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
    imperfect_mid_2: _, Stem, Stem;
    imperfect_mid_3: Stem, _, Stem;
    imperfect_pass_2: _, Stem, Stem;
    imperfect_pass_3: Stem, _, Stem;
    infinitive_pres: Stem, _, _;
    participle_pres: Stem, _, _;
    participle_aor: Recessive, _, _;
    ),
    // 14, `θῐγγᾰνω`: 7 words. Like 0 (`ἐχω`), except in 6 cells.
    pattern!("θῐγγᾰνω", 7, like 0;
    aorist_subj_pass_1: Stem, _, _;
    aorist_subj_pass_2: Stem, _, _;
    aorist_subj_pass_3: Stem, _, _;
    aorist_imperative_mid_2: Stem, _, _;
    infinitive_aor: Stem, Stem, _;
    ),
    // 15, `ἐπῐκᾰλεω`: 7 words. Like 2 (`ἀξῐοω`), except in 27 cells.
    pattern!("ἐπῐκᾰλεω", 7, like 2;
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
    // 16, `μῐμνησκω`: 6 words. Like 0 (`ἐχω`), except in 4 cells.
    pattern!("μῐμνησκω", 6, like 0;
    aorist_subj_pass_1: Stem, _, _;
    aorist_subj_pass_2: Stem, _, _;
    aorist_subj_pass_3: Stem, _, _;
    participle_aor: Recessive, _, _;
    ),
    // 17, `ἐπεχω`: 6 words. Like 10 (`ἀγω`), except in 8 cells.
    pattern!("ἐπεχω", 6, like 10;
    imperfect_act_1: NextToLast, _, _;
    imperfect_act_2: NextToLast, _, _;
    imperfect_act_3: NextToLast, _, NextToLast;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    ),
    // 18, `ἐπερχομαι`: 5 words. Like 0 (`ἐχω`), except in 6 cells.
    pattern!("ἐπερχομαι", 5, like 0;
    aorist_ind_act_1: NextToLast, _, _;
    aorist_ind_act_2: NextToLast, _, _;
    aorist_ind_act_3: NextToLast, _, NextToLast;
    infinitive_aor: Last, _, _;
    participle_aor: Last, _, _;
    ),
    // 19, `λᾰμβᾰνω`: 4 words. Like 14 (`θῐγγᾰνω`), except in 1 cell.
    pattern!("λᾰμβᾰνω", 4, like 14;
    aorist_imperative_act_2: Stem, _, _;
    ),
    // 20, `κᾰτᾰβαινω`: 3 words. Like 0 (`ἐχω`), except in 12 cells.
    pattern!("κᾰτᾰβαινω", 3, like 0;
    aorist_subj_act_1: Stem, _, Stem;
    aorist_subj_act_2: Stem, Stem, Stem;
    aorist_subj_act_3: Stem, Stem, Stem;
    aorist_opt_act_1: _, _, Stem;
    aorist_opt_act_2: _, Stem, Stem;
    aorist_opt_act_3: _, _, Stem;
    ),
    // 21, `πᾰρᾰκελευομαι`: 1 word. Like 12 (`μῡκᾰομαι`), except in 11 cells.
    pattern!("πᾰρᾰκελευομαι", 1, like 12;
    imperfect_act_1: _, _, Stem;
    imperfect_act_2: _, Stem, Stem;
    imperfect_mid_2: _, Stem, Stem;
    imperfect_mid_3: Stem, _, Stem;
    imperfect_pass_2: _, Stem, Stem;
    imperfect_pass_3: Stem, _, Stem;
    ),
    // 22, `δᾰμαζω`: 1 word. Like 0 (`ἐχω`), except in 27 cells.
    pattern!("δᾰμαζω", 1, like 0;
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
    // 23, `περθω`: 1 word. Like 0 (`ἐχω`), except in 2 cells.
    pattern!("περθω", 1, like 0;
    aorist_imperative_mid_2: Ending, _, _;
    infinitive_aor: _, Ending, _;
    ),
];

/// Every accent class: a pattern and the stem's accented syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentClass {
    /// Pattern `ἐχω`, the stem accented on its next-to-last: 674 words.
    Ἐχω,
    /// Pattern `ποιεω`, the stem accented on its next-to-last: 263 words.
    Ποιεω,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 3 from the end: 170 words.
    Ἀξῐοω,
    /// Pattern `ἐχω`, the stem accented on its syllable 3 from the end: 130 words.
    Οἰομαι,
    /// Pattern `καθιζω`, the stem accented on its next-to-last: 130 words.
    Καθιζω,
    /// Pattern `ὁρῐζω`, the stem accented on its next-to-last: 52 words.
    Ὁρῐζω,
    /// Pattern `ῥηγνῡμῐ`, the stem accented on its syllable 3 from the end: 24 words.
    Ῥηγνῡμῐ,
    /// Pattern `ἀνῐστημῐ`, the stem accented on its syllable 3 from the end: 24 words.
    Ἀνῐστημῐ,
    /// Pattern `ὁρῐζω`, the stem accented on its syllable 3 from the end: 18 words.
    Ἀνατρεχω,
    /// Pattern `στειχω`, the stem accented on its next-to-last: 17 words.
    Στειχω,
    /// Pattern `ποιεω`, the stem accented on its syllable 3 from the end: 14 words.
    Χρᾰομαι,
    /// Pattern `ἀξῐοω`, the stem accented on its syllable 4 from the end: 13 words.
    Ἡγεομαι,
    /// Pattern `ἀξῐοω`, never on the stem: 12 words.
    Εὐλαβεομαι,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 4 from the end: 8 words.
    Ἀναιρεω,
    /// Pattern `τῐθημῐ`, the stem accented on its syllable 3 from the end: 8 words.
    Τῐθημῐ,
    /// Pattern `καθιζω`, the stem accented on its syllable 3 from the end: 7 words.
    Λογῐζομαι,
    /// Pattern `στειχω`, the stem accented on its syllable 3 from the end: 7 words.
    Ἐπορον,
    /// Pattern `χεω`, the stem accented on its next-to-last: 7 words.
    Χεω,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on the lemma's last syllable: 6 words.
    Πῠροω,
    /// Pattern `θῐγγᾰνω`, the stem accented on its next-to-last: 6 words.
    Θῐγγᾰνω,
    /// Pattern `μῐμνησκω`, the stem accented on its next-to-last: 6 words.
    Μῐμνησκω,
    /// Pattern `ἐχω`, the stem accented on the lemma's last syllable: 4 words.
    Δει,
    /// Pattern `ἀξῐοω`, the stem accented on its next-to-last: 4 words.
    Εἰμῐ,
    /// Pattern `ἀναιρεω`, the stem accented on its syllable 3 from the end: 4 words.
    Περῐοραω,
    /// Pattern `ἀγω`, the stem accented on its next-to-last: 4 words.
    Ἀγω,
    /// Pattern `μῡκᾰομαι`, the stem accented on its syllable 3 from the end: 4 words.
    Δῐασκοπεω,
    /// Pattern `ἐπῐκᾰλεω`, the stem accented on its syllable 3 from the end: 4 words.
    Ἐπῐκᾰλεω,
    /// Pattern `λᾰμβᾰνω`, the stem accented on its next-to-last: 4 words.
    Λᾰμβᾰνω,
    /// Pattern `ἐχω`, the stem accented on its syllable 4 from the end: 3 words.
    Θεᾰομαι,
    /// Pattern `ἀγω`, the stem accented on its syllable 3 from the end: 3 words.
    Αἱρεω,
    /// Pattern `μῡκᾰομαι`, the stem accented on its next-to-last: 3 words.
    Κοινοω,
    /// Pattern `ἐπῐκᾰλεω`, the stem accented on its next-to-last: 3 words.
    Τελεω,
    /// Pattern `ἐπεχω`, the stem accented on its next-to-last: 3 words.
    Ἐπεχω,
    /// Pattern `ἐπεχω`, the stem accented on its syllable 3 from the end: 3 words.
    Ἀντεχω,
    /// Pattern `ἐπερχομαι`, the stem accented on its syllable 4 from the end: 3 words.
    Ἐπερχομαι,
    /// Pattern `ποιεω`, the stem accented on the lemma's last syllable: 2 words.
    Ὠχρῐω,
    /// Pattern `ἐπερχομαι`, the stem accented on its next-to-last: 2 words.
    Ἐφεπω,
    /// Pattern `κᾰτᾰβαινω`, the stem accented on its next-to-last: 2 words.
    Κᾰτᾰβαινω,
    /// Pattern `ἐχω`, never on the stem: 1 word.
    Περνημῐ,
    /// Pattern `ποιεω`, never on the stem: 1 word.
    Ἀλαομαι,
    /// Pattern `ποιεω`, the stem accented on its syllable 4 from the end: 1 word.
    Μωμᾰομαι,
    /// Pattern `ῥηγνῡμῐ`, the stem accented on its next-to-last: 1 word.
    Κῐω,
    /// Pattern `στειχω`, the stem accented on its syllable 4 from the end: 1 word.
    Αἰσθᾰνομαι,
    /// Pattern `ἀναιρεω`, the stem accented on its next-to-last: 1 word.
    Διπλοω,
    /// Pattern `χεω`, the stem accented on the lemma's last syllable: 1 word.
    Μειδᾰω,
    /// Pattern `ἀγω`, the stem accented on its syllable 4 from the end: 1 word.
    Ἀνερχομαι,
    /// Pattern `μῡκᾰομαι`, the stem accented on its syllable 4 from the end: 1 word.
    Μῡκᾰομαι,
    /// Pattern `ἀρᾰρῐσκω`, the stem accented on its syllable 3 from the end: 1 word.
    Ἀρᾰρῐσκω,
    /// Pattern `θῐγγᾰνω`, the stem accented on its syllable 3 from the end: 1 word.
    Πῠνθανομαι,
    /// Pattern `κᾰτᾰβαινω`, the stem accented on its syllable 3 from the end: 1 word.
    Ἁλῐσκομαι,
    /// Pattern `πᾰρᾰκελευομαι`, the stem accented on its syllable 3 from the end: 1 word.
    Πᾰρᾰκελευομαι,
    /// Pattern `δᾰμαζω`, the stem accented on its next-to-last: 1 word.
    Δᾰμαζω,
    /// Pattern `περθω`, the stem accented on its next-to-last: 1 word.
    Περθω,
}

impl AccentClass {
    /// Every class, in order.
    pub const ALL: [AccentClass; 53] = [
        AccentClass::Ἐχω,
        AccentClass::Ποιεω,
        AccentClass::Ἀξῐοω,
        AccentClass::Οἰομαι,
        AccentClass::Καθιζω,
        AccentClass::Ὁρῐζω,
        AccentClass::Ῥηγνῡμῐ,
        AccentClass::Ἀνῐστημῐ,
        AccentClass::Ἀνατρεχω,
        AccentClass::Στειχω,
        AccentClass::Χρᾰομαι,
        AccentClass::Ἡγεομαι,
        AccentClass::Εὐλαβεομαι,
        AccentClass::Ἀναιρεω,
        AccentClass::Τῐθημῐ,
        AccentClass::Λογῐζομαι,
        AccentClass::Ἐπορον,
        AccentClass::Χεω,
        AccentClass::Πῠροω,
        AccentClass::Θῐγγᾰνω,
        AccentClass::Μῐμνησκω,
        AccentClass::Δει,
        AccentClass::Εἰμῐ,
        AccentClass::Περῐοραω,
        AccentClass::Ἀγω,
        AccentClass::Δῐασκοπεω,
        AccentClass::Ἐπῐκᾰλεω,
        AccentClass::Λᾰμβᾰνω,
        AccentClass::Θεᾰομαι,
        AccentClass::Αἱρεω,
        AccentClass::Κοινοω,
        AccentClass::Τελεω,
        AccentClass::Ἐπεχω,
        AccentClass::Ἀντεχω,
        AccentClass::Ἐπερχομαι,
        AccentClass::Ὠχρῐω,
        AccentClass::Ἐφεπω,
        AccentClass::Κᾰτᾰβαινω,
        AccentClass::Περνημῐ,
        AccentClass::Ἀλαομαι,
        AccentClass::Μωμᾰομαι,
        AccentClass::Κῐω,
        AccentClass::Αἰσθᾰνομαι,
        AccentClass::Διπλοω,
        AccentClass::Μειδᾰω,
        AccentClass::Ἀνερχομαι,
        AccentClass::Μῡκᾰομαι,
        AccentClass::Ἀρᾰρῐσκω,
        AccentClass::Πῠνθανομαι,
        AccentClass::Ἁλῐσκομαι,
        AccentClass::Πᾰρᾰκελευομαι,
        AccentClass::Δᾰμαζω,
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
pub static CLASSES: [StressClass<'static>; 53] = [
    StressClass {
        name: Cow::Borrowed("ἐχω"),
        pattern: 0, // ἐχω
        vowel: Some(1),
        words: 674,
    },
    StressClass {
        name: Cow::Borrowed("ποιεω"),
        pattern: 1, // ποιεω
        vowel: Some(1),
        words: 263,
    },
    StressClass {
        name: Cow::Borrowed("ἀξῐοω"),
        pattern: 2, // ἀξῐοω
        vowel: Some(2),
        words: 170,
    },
    StressClass {
        name: Cow::Borrowed("οἰομαι"),
        pattern: 0, // ἐχω
        vowel: Some(2),
        words: 130,
    },
    StressClass {
        name: Cow::Borrowed("καθιζω"),
        pattern: 3, // καθιζω
        vowel: Some(1),
        words: 130,
    },
    StressClass {
        name: Cow::Borrowed("ὁρῐζω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(1),
        words: 52,
    },
    StressClass {
        name: Cow::Borrowed("ῥηγνῡμῐ"),
        pattern: 5, // ῥηγνῡμῐ
        vowel: Some(2),
        words: 24,
    },
    StressClass {
        name: Cow::Borrowed("ἀνῐστημῐ"),
        pattern: 7, // ἀνῐστημῐ
        vowel: Some(2),
        words: 24,
    },
    StressClass {
        name: Cow::Borrowed("ἀνατρεχω"),
        pattern: 4, // ὁρῐζω
        vowel: Some(2),
        words: 18,
    },
    StressClass {
        name: Cow::Borrowed("στειχω"),
        pattern: 6, // στειχω
        vowel: Some(1),
        words: 17,
    },
    StressClass {
        name: Cow::Borrowed("χρᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(2),
        words: 14,
    },
    StressClass {
        name: Cow::Borrowed("ἡγεομαι"),
        pattern: 2, // ἀξῐοω
        vowel: Some(3),
        words: 13,
    },
    StressClass {
        name: Cow::Borrowed("εὐλαβεομαι"),
        pattern: 2, // ἀξῐοω
        vowel: None,
        words: 12,
    },
    StressClass {
        name: Cow::Borrowed("ἀναιρεω"),
        pattern: 8, // ἀναιρεω
        vowel: Some(3),
        words: 8,
    },
    StressClass {
        name: Cow::Borrowed("τῐθημῐ"),
        pattern: 11, // τῐθημῐ
        vowel: Some(2),
        words: 8,
    },
    StressClass {
        name: Cow::Borrowed("λογῐζομαι"),
        pattern: 3, // καθιζω
        vowel: Some(2),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("ἐπορον"),
        pattern: 6, // στειχω
        vowel: Some(2),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("χεω"),
        pattern: 9, // χεω
        vowel: Some(1),
        words: 7,
    },
    StressClass {
        name: Cow::Borrowed("πῠροω"),
        pattern: 13, // ἀρᾰρῐσκω
        vowel: Some(0),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("θῐγγᾰνω"),
        pattern: 14, // θῐγγᾰνω
        vowel: Some(1),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("μῐμνησκω"),
        pattern: 16, // μῐμνησκω
        vowel: Some(1),
        words: 6,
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
        name: Cow::Borrowed("περῐοραω"),
        pattern: 8, // ἀναιρεω
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἀγω"),
        pattern: 10, // ἀγω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("δῐασκοπεω"),
        pattern: 12, // μῡκᾰομαι
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("ἐπῐκᾰλεω"),
        pattern: 15, // ἐπῐκᾰλεω
        vowel: Some(2),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("λᾰμβᾰνω"),
        pattern: 19, // λᾰμβᾰνω
        vowel: Some(1),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("θεᾰομαι"),
        pattern: 0, // ἐχω
        vowel: Some(3),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("αἱρεω"),
        pattern: 10, // ἀγω
        vowel: Some(2),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("κοινοω"),
        pattern: 12, // μῡκᾰομαι
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("τελεω"),
        pattern: 15, // ἐπῐκᾰλεω
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ἐπεχω"),
        pattern: 17, // ἐπεχω
        vowel: Some(1),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ἀντεχω"),
        pattern: 17, // ἐπεχω
        vowel: Some(2),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ἐπερχομαι"),
        pattern: 18, // ἐπερχομαι
        vowel: Some(3),
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("ὠχρῐω"),
        pattern: 1, // ποιεω
        vowel: Some(0),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("ἐφεπω"),
        pattern: 18, // ἐπερχομαι
        vowel: Some(1),
        words: 2,
    },
    StressClass {
        name: Cow::Borrowed("κᾰτᾰβαινω"),
        pattern: 20, // κᾰτᾰβαινω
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
        name: Cow::Borrowed("μωμᾰομαι"),
        pattern: 1, // ποιεω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("κῐω"),
        pattern: 5, // ῥηγνῡμῐ
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("αἰσθᾰνομαι"),
        pattern: 6, // στειχω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("διπλοω"),
        pattern: 8, // ἀναιρεω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μειδᾰω"),
        pattern: 9, // χεω
        vowel: Some(0),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἀνερχομαι"),
        pattern: 10, // ἀγω
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("μῡκᾰομαι"),
        pattern: 12, // μῡκᾰομαι
        vowel: Some(3),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἀρᾰρῐσκω"),
        pattern: 13, // ἀρᾰρῐσκω
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("πῠνθανομαι"),
        pattern: 14, // θῐγγᾰνω
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("ἁλῐσκομαι"),
        pattern: 20, // κᾰτᾰβαινω
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("πᾰρᾰκελευομαι"),
        pattern: 21, // πᾰρᾰκελευομαι
        vowel: Some(2),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("δᾰμαζω"),
        pattern: 22, // δᾰμαζω
        vowel: Some(1),
        words: 1,
    },
    StressClass {
        name: Cow::Borrowed("περθω"),
        pattern: 23, // περθω
        vowel: Some(1),
        words: 1,
    },
];

use AccentClass::*;

/// Which class a word is of: 47 rules and 924 listed words.
pub const CLASS: Choice<'static, AccentClass> = flexion::choice! {
    rules {
        "" => [Ἐχω 674, Ποιεω 263, Ἀξῐοω 170, Οἰομαι 130, Καθιζω 130, Ὁρῐζω 52, Ῥηγνῡμῐ 24, Ἀνῐστημῐ 24, Ἀνατρεχω 18, Στειχω 17, Χρᾰομαι 14, Ἡγεομαι 13, Εὐλαβεομαι 12, Ἀναιρεω 8, Τῐθημῐ 8, Λογῐζομαι 7, Ἐπορον 7, Χεω 7, Πῠροω 6, Θῐγγᾰνω 6, Μῐμνησκω 6, Δει 4, Εἰμῐ 4, Περῐοραω 4, Ἀγω 4, Δῐασκοπεω 4, Ἐπῐκᾰλεω 4, Λᾰμβᾰνω 4, Θεᾰομαι 3, Αἱρεω 3, Κοινοω 3, Τελεω 3, Ἐπεχω 3, Ἀντεχω 3, Ἐπερχομαι 3, Ὠχρῐω 2, Ἐφεπω 2, Κᾰτᾰβαινω 2, Περνημῐ 1, Ἀλαομαι 1, Μωμᾰομαι 1, Κῐω 1, Αἰσθᾰνομαι 1, Διπλοω 1, Μειδᾰω 1, Ἀνερχομαι 1, Μῡκᾰομαι 1, Ἀρᾰρῐσκω 1, Πῠνθανομαι 1, Ἁλῐσκομαι 1, Πᾰρᾰκελευομαι 1, Δᾰμαζω 1, Περθω 1],
        "ε" => [Οἰομαι 5],
        "ι" => [Οἰομαι 92, Ῥηγνῡμῐ 24, Ἀνῐστημῐ 24, Χρᾰομαι 14, Ἡγεομαι 13, Εὐλαβεομαι 10, Ἐχω 8, Τῐθημῐ 8, Λογῐζομαι 7, Ἀνατρεχω 5, Ἐπορον 4, Ἐπερχομαι 3, Εἰμῐ 2, Ἀξῐοω 1, Ἀναιρεω 1, Δει 1, Δῐασκοπεω 1, Θεᾰομαι 1, Ἐπεχω 1, Περνημῐ 1, Ἀλαομαι 1, Μωμᾰομαι 1, Αἰσθᾰνομαι 1, Ἀνερχομαι 1, Μῡκᾰομαι 1, Πῠνθανομαι 1, Ἁλῐσκομαι 1, Πᾰρᾰκελευομαι 1],
        "αμαι" => [Ἀνῐστημῐ 5, Οἰομαι 1],
        "ομαι" => [Οἰομαι 82, Ἡγεομαι 13, Χρᾰομαι 12, Εὐλαβεομαι 10, Λογῐζομαι 5, Ἀνατρεχω 4, Ἐπερχομαι 3, Ἐπορον 2, Ἀναιρεω 1, Δῐασκοπεω 1, Θεᾰομαι 1, Ἐπεχω 1, Ἀλαομαι 1, Μωμᾰομαι 1, Αἰσθᾰνομαι 1, Ἀνερχομαι 1, Μῡκᾰομαι 1, Πῠνθανομαι 1, Ἁλῐσκομαι 1, Πᾰρᾰκελευομαι 1],
        "εομαι" => [Ἡγεομαι 7, Χρᾰομαι 5, Εὐλαβεομαι 4, Οἰομαι 3, Ἀναιρεω 1],
        "ζομαι" => [Οἰομαι 16, Λογῐζομαι 3, Ἐπορον 1],
        "ρχομαι" => [Ἐπερχομαι 3, Οἰομαι 1, Εὐλαβεομαι 1, Ἀνερχομαι 1],
        "υμαι" => [Ἐχω 2, Ἐπορον 2, Οἰομαι 1],
        "μι" => [Ῥηγνῡμῐ 24, Ἀνῐστημῐ 19, Τῐθημῐ 7, Οἰομαι 3, Ἐχω 2, Χρᾰομαι 2, Λογῐζομαι 2, Εἰμῐ 2, Ἀξῐοω 1, Ἀνατρεχω 1, Περνημῐ 1],
        "ημι" => [Ἀνῐστημῐ 19, Τῐθημῐ 5, Ἐχω 1, Ἀξῐοω 1, Ῥηγνῡμῐ 1, Εἰμῐ 1, Περνημῐ 1],
        "θημι" => [Τῐθημῐ 4],
        "υμι" => [Ῥηγνῡμῐ 21, Λογῐζομαι 2, Οἰομαι 1, Ἀνατρεχω 1],
        "οι" => [Ἐχω 2],
        "ν" => [Οἰομαι 16, Στειχω 5, Ἐπορον 3],
        "ω" => [Ἐχω 661, Ποιεω 263, Ἀξῐοω 169, Καθιζω 130, Ὁρῐζω 52, Οἰομαι 15, Ἀνατρεχω 13, Στειχω 12, Ἀναιρεω 7, Χεω 7, Πῠροω 6, Θῐγγᾰνω 6, Μῐμνησκω 6, Περῐοραω 4, Ἀγω 4, Ἐπῐκᾰλεω 4, Λᾰμβᾰνω 4, Δει 3, Δῐασκοπεω 3, Αἱρεω 3, Κοινοω 3, Τελεω 3, Ἀντεχω 3, Εἰμῐ 2, Ἐπεχω 2, Ὠχρῐω 2, Ἐφεπω 2, Κᾰτᾰβαινω 2, Εὐλαβεομαι 1, Κῐω 1, Διπλοω 1, Μειδᾰω 1, Ἀρᾰρῐσκω 1, Δᾰμαζω 1, Περθω 1],
        "αω" => [Ποιεω 57, Ἀξῐοω 29, Ἐχω 19, Περῐοραω 3, Λᾰμβᾰνω 2, Οἰομαι 1, Δῐασκοπεω 1, Κοινοω 1, Μειδᾰω 1],
        "ραω" => [Ποιεω 3, Περῐοραω 3, Ἀξῐοω 2, Λᾰμβᾰνω 2, Κοινοω 1],
        "φαω" => [Ἐχω 3],
        "βω" => [Ἐχω 11],
        "γω" => [Ἐχω 22, Ἀγω 2, Καθιζω 1, Ὁρῐζω 1, Στειχω 1, Ἐφεπω 1],
        "δω" => [Ἐχω 18, Μῐμνησκω 1],
        "εω" => [Ποιεω 153, Ἀξῐοω 113, Ἐχω 29, Ἀναιρεω 7, Χεω 7, Πῠροω 5, Ἐπῐκᾰλεω 4, Καθιζω 3, Τελεω 3, Δῐασκοπεω 2, Οἰομαι 1, Περῐοραω 1, Αἱρεω 1, Κοινοω 1],
        "γεω" => [Ποιεω 24, Ἀξῐοω 11, Ἐχω 1],
        "λεω" => [Ἀξῐοω 17, Ποιεω 8, Ἐχω 5, Ἐπῐκᾰλεω 4, Χεω 1, Τελεω 1],
        "οπεω" => [Ποιεω 3, Ἀξῐοω 2, Δῐασκοπεω 2],
        "ιρεω" => [Ἀναιρεω 7, Ἀξῐοω 1, Πῠροω 1, Αἱρεω 1],
        "ζω" => [Ἐχω 127, Καθιζω 96, Ὁρῐζω 8, Εἰμῐ 2, Ὠχρῐω 1, Δᾰμαζω 1],
        "αζω" => [Ἐχω 77, Ὁρῐζω 4, Εἰμῐ 1, Δᾰμαζω 1],
        "ιζω" => [Καθιζω 95, Ἐχω 34, Ὁρῐζω 3],
        "υζω" => [Ἐχω 8],
        "θω" => [Ἐχω 19, Οἰομαι 1, Στειχω 1, Περθω 1],
        "ιω" => [Ἐχω 22, Καθιζω 1, Ὁρῐζω 1, Ὠχρῐω 1, Κῐω 1],
        "κω" => [Ἐχω 31, Ὁρῐζω 6, Μῐμνησκω 4, Δει 1, Λᾰμβᾰνω 1, Ἀρᾰρῐσκω 1],
        "λω" => [Ἐχω 20, Καθιζω 6],
        "νω" => [Ἐχω 37, Ὁρῐζω 29, Καθιζω 14, Ἀνατρεχω 11, Οἰομαι 7, Θῐγγᾰνω 6, Αἱρεω 2, Κᾰτᾰβαινω 2, Δει 1, Ἀγω 1, Λᾰμβᾰνω 1],
        "ανω" => [Ἐχω 12, Θῐγγᾰνω 6, Αἱρεω 2, Λᾰμβᾰνω 1],
        "οω" => [Ποιεω 53, Ἀξῐοω 27, Ἐχω 9, Οἰομαι 1, Εὐλαβεομαι 1, Πῠροω 1, Κοινοω 1, Διπλοω 1],
        "πω" => [Ἐχω 17, Στειχω 3, Ἐφεπω 1],
        "ιπω" => [Στειχω 3, Ἐχω 1],
        "ρω" => [Ἐχω 23, Καθιζω 7, Ὁρῐζω 4, Στειχω 1],
        "σω" => [Ἐχω 48, Στειχω 2, Μῐμνησκω 1],
        "τω" => [Ἐχω 46, Οἰομαι 1, Καθιζω 1, Ὁρῐζω 1, Ἀγω 1],
        "υω" => [Ἐχω 124, Οἰομαι 2, Ὁρῐζω 1, Στειχω 1],
        "φω" => [Ἐχω 15],
        "χω" => [Ἐχω 15, Στειχω 3, Ἀντεχω 3, Ἀνατρεχω 2, Ἐπεχω 2, Οἰομαι 1, Ὁρῐζω 1],
        "τεχω" => [Ἀντεχω 3],
    }
    listed {
        Ἐχω => [
            "αγρεω", "αδω", "αειδω", "αεξω", "αθανατιζω", "αθροιζω", "αισσω", "αιτιζω", "αιχμαζω",
            "ακοντιζω", "ακουω", "αλειφω", "αλεξω", "αλιζω", "αμειβω", "αναβοαω", "αναγκαζω",
            "αναλισκω", "ανδανω", "ανυω", "αποθραυω", "απτω", "αρδω", "αρεσκω", "αριθμεω", "αρμοζω",
            "αροω", "αρχω", "αστραπτω", "ατιταλλω", "αυξανω", "αυω", "βαινω", "βαπτιζω", "βασταζω",
            "βδεω", "βιβαζω", "βινεω", "βινητιαω", "βλαπτω", "βλαστανω", "βλεπω", "βλιττω", "βλυζω",
            "βρασσω", "βρεχω", "βρυαζω", "βρυκω", "βρυχω", "γαμιζω", "γαναω", "γανυμαι", "γηρασκω",
            "γλυφω", "γναμπτω", "γοαω", "γρυλιζω", "δαιζω", "δαρθανω", "δειγματιζω", "δειδω",
            "δεμω", "δηιοω", "δηοω", "διαβαινω", "διαιταω", "διαπερθω", "διαρπαζω", "διασωζω",
            "διαφερω", "διαχεω", "διδασκω", "διδρασκω", "δοξαζω", "δραπετευω", "δυπτω", "δυω",
            "εδω", "εθελω", "εικαζω", "εικω", "ειλω", "ειμι", "ειρω", "ελαυνω", "ελεγχω", "ελελιζω",
            "ελκυω", "ελπω", "εναριζω", "ενυπνιαζω", "εξαγρεω", "εορταζω", "επαινεω", "επαλθαινω",
            "επιληθω", "επιφερω", "ερδω", "ερειδω", "ερειπω", "ερπυζω", "ερπω", "ερυθραινω",
            "ερυκω", "ερυω", "εσθιω", "ευδω", "εχω", "εψω", "ζωοποιεω", "ηδυνω", "θαλλω", "θαπτω",
            "θαρρεω", "θναισκω", "θρασσω", "θραυω", "θυω", "θωαδδω", "θωαω", "θωεω", "ιαλλω", "ιζω",
            "ικω", "ιναω", "ιουδαιζω", "ιχαναω", "ιχθυαω", "καθημαι", "καιω", "κακοω", "καλεω",
            "καλυπτω", "καμπτω", "καπτω", "καταβοαω", "καταδυω", "καταπαιδεραστεω", "κατειργω",
            "κατοικοφθορεω", "κεαζω", "κειμαι", "κελλω", "κευθω", "κηδω", "κλαζω", "κλειδοω",
            "κλεπτω", "κναπτω", "κνιζω", "κονιω", "κοπιαω", "κορυσσω", "κραζω", "κρατευω",
            "κρητιζω", "κρουω", "κρυπτω", "κτιζω", "κυλινδω", "λαγαιω", "λαθω", "λαιφασσω", "λαμπω",
            "λασκω", "λατρειω", "λαφυσσω", "λαχαινω", "λεγω", "λιζω", "λιμαινω", "λουω", "λυζω",
            "λυπεω", "μανθανω", "μαρμαιρω", "μαστιζω", "μεθυσκω", "μειλισσω", "μελεταω", "μελπω",
            "μελω", "μενω", "μετακαλεω", "μεταφερω", "μηδιζω", "μηχανορραφεω", "μυκτηριζω", "μωλεω",
            "ναιω", "νασσω", "νεκραγωγεω", "νηστευω", "νιζω", "νοσοκομεω", "νουθετεω", "ξεω",
            "ξυμφερω", "οιδανω", "ολισθανω", "ονομαζω", "ορυσσω", "παγιδευω", "παραινεω",
            "παρουσιαζω", "πατασσω", "πεδαω", "πειθω", "πειρω", "πεκω", "πεπνυμαι", "πεσσω",
            "πιαζω", "πιεζω", "πλαζω", "πλεκω", "πληθω", "πλησιαζω", "πλησσω", "πλωω", "πνιγω",
            "ποθεω", "πραδδω", "πρασσω", "πραττω", "πρηθω", "προκαταπονεω", "προυφειλω", "πτησσω",
            "πτισσω", "πτοεω", "πτυσσω", "πτυω", "πωλεω", "ραπτω", "ρεζω", "ρεμβω", "ρεπω",
            "ριπταζω", "ριπτω", "ρωμαιζω", "σαβαζω", "σαιρω", "σαμαινω", "σαττω", "σευω", "σηθω",
            "σηκοω", "σημειοω", "σηπω", "σιζω", "σκανδαλιζω", "σκαπτω", "σκηπτω", "σκυλευω",
            "σκυλλω", "σμηχω", "σπενδω", "σπερχω", "σπιζω", "σταθμαω", "στεργω", "στεφω",
            "στιγματιζω", "στιζω", "στιλβω", "στραβιζω", "στρεφω", "στρωματιζω", "συμφερω",
            "συριζω", "σφιγγω", "σφυζω", "σχαζω", "σχεδιαζω", "ταρβεω", "ταρχυω", "τευχω", "τηκω",
            "τινασσω", "τινω", "τρεφω", "τρεω", "τριβω", "τριζω", "τρυγαω", "τρυφαω", "τυμβευω",
            "τυπτω", "τυφω", "υποφερω", "υω", "φαινω", "φαρω", "φαω", "φερβω", "φερω", "φημι",
            "φθανω", "φλεω", "φοινικιζω", "φρασσω", "φρισσω", "φυλασσω", "φυρω", "φυω", "χαιρω",
            "χαλαω", "χανδανω", "χαοω", "χατιζω", "χολοω", "χρησιμευω", "ψαλλω", "ψυχω",
        ],
        Ποιεω => [
            "βιοω", "βοαω", "βολεω", "γηθεω", "γυμνοω", "δεω", "διακονεω", "δουπεω", "εκλυτροω",
            "ενδεω", "ζωογονεω", "καναχεω", "κηλεω", "κινεω", "κλαω", "κναω", "κομαω", "κοσμεω",
            "κτυπεω", "λαλεω", "λαρκοφορεω", "λογχοβολεω", "λουτιαω", "λυσιτελεω", "μηχαναω",
            "μισεω", "μοσχοποιεω", "ναω", "νεαω", "νεικεω", "νεω", "ουρεω", "παταγεω", "πειναω",
            "πιλεω", "πονεω", "ριγεω", "σμαραγεω", "σμαω", "σπαω", "τελεοδρομεω", "τελευταω",
            "τραγωδεω", "φιλεω", "φορεω", "φωνομαχεω", "χαριτοω", "χοω",
        ],
        Ἀξῐοω => [
            "αγαθοποιεω", "αγαλλιαω", "αγανακτεω", "αγαπαω", "αγκυλοω", "αγνοεω", "αγορανομεω",
            "αγραυλεω", "αγρυπνεω", "αδελφοκτονεω", "αδηλοω", "αδημονεω", "αδικεω", "αθετεω",
            "αθυμεω", "αινεω", "αισχοω", "αισχρουργεω", "αιτεω", "αιχμαλοω", "ακηδεω", "ακολουθεω",
            "ακοναω", "ακριβοω", "ακριτομυθεω", "αλγεω", "αλεω", "αλθεω", "αλισγεω", "αλλοιοω",
            "αλλοτριοω", "αμαυροω", "αμαω", "αμνηστεω", "αμορβεω", "ανακαλεω", "ανθεω", "ανταω",
            "αξιοω", "αοσσεω", "απελευθεροω", "απιστεω", "απλοω", "απορεω", "αργεω", "αρκεω",
            "αρρητοποιεω", "αρρητουργεω", "αρταω", "ασαω", "ασθενεω", "ασκεω", "ασυνετεω",
            "ασχαλαω", "ατεχνεω", "ατυχεω", "αυδαω", "αυθεντεω", "γεωμετρεω", "γλαγαω",
            "γλωττοδεψεω", "γλωττοποιεω", "δοκεω", "εαω", "εγκαλεω", "εκκαλεω", "ελασσοω", "ελαω",
            "ελεεω", "ελευθεροω", "εμεω", "εμπιμπρημι", "εμπολαω", "επισκοπεω", "επουλοω", "εραω",
            "ερευναω", "ερημοω", "ερωταω", "εστιαω", "ετεροζυγεω", "ευδοκεω", "ευθενεω", "ευθηνεω",
            "ευλογεω", "ευμενεω", "ευναω", "ευτυχεω", "ευχαριστεω", "εφοραω", "ηβαω", "ηθεω",
            "ηθολογεω", "ηλοω", "ηρεμεω", "ηχεω", "ιδροω", "ινεω", "ισοθεοω", "ισορροπεω",
            "ιστορεω", "ιχθυολογεω", "κολοβοω", "κομεω", "κορεω", "κραδαω", "κυβισταω",
            "μικρογραφεω", "μοναρχεω", "ξενοκτονεω", "ξυνετεω", "οδηγεω", "οιδεω", "οικειοω",
            "οικεω", "οικοδεσποτεω", "οικοδομεω", "οικονομεω", "οικοφθορεω", "οκνεω", "ολιγαρχεω",
            "ολιγοψυχεω", "ομαρτεω", "ομοιοω", "ομολογεω", "οπταω", "οργαω", "ορθοω", "ορμαω",
            "ορμεω", "ορρωδεω", "ορυζοτροφεω", "ουταω", "οχεω", "οψωνεω", "πανηγυριαρχεω", "πεκτεω",
            "προκαλεω", "σαοω", "σκιαω", "σοεω", "σπαταλαω", "σταυροω", "τειχομαχεω", "τελειοω",
            "τηταω", "τραπεω", "υλακτεω", "υμνεω", "υπνοω", "υστερεω", "υψοω", "χραισμεω",
            "χρεωστεω", "ψιλογραφεω", "ψιλοποιεω", "ωθεω", "ωμοθετεω",
        ],
        Οἰομαι => [
            "ααω", "αγωνιζομαι", "αιδομαι", "αινισσομαι", "αιτιαομαι", "αλινω", "αλυω", "αναινομαι",
            "ασπαζομαι", "αχθομαι", "βαμβαινω", "βλεμεαινω", "βουλομαι", "γεγενησθω", "δειλομαι",
            "δερκομαι", "διδωμι", "δυναμαι", "επισευω", "επιτρεχω", "επομαι", "εργαζομαι",
            "ερευγομαι", "ερχομαι", "ευχομαι", "ηδομαι", "ιαινω", "ιθυνω", "ιλασκομαι", "καινυμαι",
            "καταχραομαι", "κελομαι", "κταομαι", "λεχομαι", "ληζομαι", "λιαζομαι", "λισσομαι",
            "μαντευομαι", "μαστιγοω", "μειρομαι", "μηδομαι", "νεομαι", "νισσομαι", "οδυσσομαι",
            "οιομαι", "οιχομαι", "ολλυμι", "ομαδεω", "ορμαινω", "οσφραινομαι", "περδομαι",
            "πετομαι", "πλισσομαι", "προμηθεομαι", "σεβομαι", "σκεπτομαι", "σκυδμαινω",
            "στοχαζομαι", "τεθνηκετω", "τεθνηκοιη", "τεθνηκοιησ", "τεθνηκοιμι", "τερσομαι",
            "φθεγγομαι", "χαζομαι", "ωνεομαι",
        ],
        Καθιζω => [
            "αγγελλω", "αγειρω", "αθροιζω", "απαγχονιζω", "αττικιζω", "βαλλω", "δερω", "διαρρεω",
            "εγειρω", "εθιζω", "ελληνιζω", "ελπιζω", "επιφαινω", "ερεθιζω", "ευαγγελιζω", "ευρυνω",
            "θεινω", "καθιζω", "καπνιζω", "κειρω", "κλαιω", "κλινω", "κρατυνω", "κρινω", "κτεινω",
            "κυπτω", "λεγω", "μακαριζω", "μεριζω", "νεμω", "νεω", "ξηραινω", "ξυμμενω", "ομφυνω",
            "οπλιζω", "περιτειχιζω", "πνεω", "ποδιζω", "ποιμαινω", "πραυνω", "ραντιζω", "ραπιζω",
            "σκελλω", "σολοικιζω", "σπειρω", "στελλω", "στηριζω", "συγχρονιζω", "συρω", "τεινω",
            "τελλω", "τιλλω", "υποστηριζω", "φθειρω", "χεζω", "χλιαινω",
        ],
        Ὁρῐζω => [
            "αγοραζω", "αειρω", "αιρω", "αντιλεγω", "βαθυνω", "βαρυνω", "βλωσκω", "βραδυνω",
            "γιγνωσκω", "ειρω", "ετοιμαζω", "θνησκω", "θρωσκω", "καθαιρω", "καινω", "καμνω",
            "καταθνησκω", "κερδαινω", "κραινω", "λεπτυνω", "λευκαινω", "μαραινω", "μελαινω",
            "μηκυνω", "μηνιω", "μιαινω", "μολυνω", "μωραινω", "οριζω", "παχυνω", "πελαζω",
            "περαινω", "περιτρεχω", "πημαινω", "πιαινω", "πινω", "πιπτω", "πλατυνω", "πληθυνω",
            "πλυνω", "πορσυνω", "προαγορευω", "ραινω", "ροδιζω", "ρυπαινω", "σημαινω", "σκιαζω",
            "σωζω", "τεμνω", "χαλεπαινω", "χαριζω", "χασκω",
        ],
        Ῥηγνῡμῐ => [
            "δεικνυμι", "διιστημι", "εμπηγνυμι", "εννυμι", "κατειμι", "κεραννυμι", "κορεννυμι",
            "κρεμαννυμι", "μιγνυμι", "ορνυμι", "πεταννυμι", "πηγνυμι", "προειμι", "προσμειγνυμι",
            "ρηγνυμι", "σβεννυμι", "στρωννυμι",
        ],
        Ἀνῐστημῐ => [
            "αγαμαι", "ανθιστημι", "ανιστημι", "αντικαθιστημι", "απανιστημι", "δαμνημι",
            "εγκαθιστημι", "εξιστημι", "εραμαι", "εφιστημι", "ιστημι", "καθιστημι", "ξυνιστημι",
            "ονινημι", "περιιστημι", "πιμπλημι", "πιμπρημι", "σκιδνημι", "υφιστημι",
        ],
        Ἀνατρεχω => [
            "αισχυνω", "αλθαινω", "αλλομαι", "αμβλυνω", "αμυνω", "ανατρεχω", "εξοτρυνω", "εριδαινω",
            "ευφραινω", "κατατρεχω", "μαινομαι", "ονομαινω", "οξυνω", "σκεδαννυμι", "τεκμαιρομαι",
            "τεκταινομαι", "υγιαινω", "υδραινω",
        ],
        Στειχω => [
            "διαλειπω", "δικειν", "ειδον", "ειπον", "εκφερω", "ελλειπω", "ηλθον", "θωρησσω",
            "κεκαδον", "κλυω", "λειπω", "ληθω", "πασχω", "στειχω", "ταρασσω", "τρεχω", "τρωγω",
        ],
        Χρᾰομαι => [
            "απειμι", "δηλεομαι", "δημοκρατεομαι", "διηγεομαι", "εξειμι", "λαχνοομαι", "λουτροομαι",
            "μηχαναομαι", "μιμεομαι", "μωκαομαι", "πλουτοκρατεομαι", "τεχναομαι", "χειροομαι",
            "χραομαι",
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
            "αναιρεω", "αφαιρεω", "διαιρεω", "εξαιρεω", "ικνεομαι", "καθαιρεω", "ξυναιρεω",
            "υφαιρεω",
        ],
        Τῐθημῐ => [
            "απειμι", "επιτιθημι", "ιημι", "κατατιθημι", "παρατιθημι", "προειμι", "προκειμαι",
            "τιθημι",
        ],
        Λογῐζομαι => [
            "δεχομαι", "λογιζομαι", "ολοφυρομαι", "ομνυμι", "στορνυμι", "υπολογιζομαι", "χαριζομαι",
        ],
        Ἐπορον => [
            "αρνυμαι", "εζομαι", "επεφνον", "επορον", "ερομαι", "εφαγον", "πταρνυμαι",
        ],
        Χεω => [
            "δεω", "ζεω", "θεω", "πλεω", "ρεω", "φυλακεω", "χεω",
        ],
        Πῠροω => [
            "εγχειρεω", "καλλιγραφεω", "κρατεω", "λακωνομανεω", "προσχωρεω", "πυροω",
        ],
        Θῐγγᾰνω => [
            "αλφανω", "αμαρτανω", "θιγγανω", "λαγχανω", "λανθανω", "τυγχανω",
        ],
        Μῐμνησκω => [
            "αμερδω", "αφυσσω", "βιβρωσκω", "μιμνησκω", "πιπρασκω", "τιτρωσκω",
        ],
        Δει => [
            "γινωσκω", "δει", "δηω", "πυρσαινω",
        ],
        Εἰμῐ => [
            "αναζω", "αποζω", "ειμι", "ημι",
        ],
        Περῐοραω => [
            "καθοραω", "περιοραω", "προοραω", "προσφωνεω",
        ],
        Ἀγω => [
            "αγω", "δακνω", "εεργω", "τικτω",
        ],
        Δῐασκοπεω => [
            "δεξιοομαι", "διασκοπεω", "επιμειδαω", "περισκοπεω",
        ],
        Ἐπῐκᾰλεω => [
            "επικαλεω", "κατακαλεω", "παρακαλεω", "συγκαλεω",
        ],
        Λᾰμβᾰνω => [
            "ευρισκω", "λαμβανω", "οραω", "παροραω",
        ],
        Θεᾰομαι => [
            "γεγενημεθα", "γεγενησο", "θεαομαι",
        ],
        Αἱρεω => [
            "αιρεω", "ξυλλαμβανω", "προκαταλαμβανω",
        ],
        Κοινοω => [
            "δραω", "κοινοω", "ποδοκτυπεω",
        ],
        Τελεω => [
            "γαμεω", "στερεω", "τελεω",
        ],
        Ἐπεχω => [
            "απεχω", "γιγνομαι", "επεχω",
        ],
        Ἀντεχω => [
            "αντεχω",
        ],
        Ἐπερχομαι => [
            "επερχομαι", "ξυνερχομαι", "προερχομαι",
        ],
        Ὠχρῐω => [
            "ζω", "ωχριω",
        ],
        Ἐφεπω => [
            "απολεγω", "εφεπω",
        ],
        Κᾰτᾰβαινω => [
            "καταβαινω", "παραβαινω",
        ],
        Περνημῐ => [
            "περνημι",
        ],
        Ἀλαομαι => [
            "αλαομαι",
        ],
        Μωμᾰομαι => [
            "μωμαομαι",
        ],
        Κῐω => [
            "κιω",
        ],
        Αἰσθᾰνομαι => [
            "αισθανομαι",
        ],
        Διπλοω => [
            "διπλοω",
        ],
        Μειδᾰω => [
            "μειδαω",
        ],
        Ἀνερχομαι => [
            "ανερχομαι",
        ],
        Μῡκᾰομαι => [
            "μυκαομαι",
        ],
        Ἀρᾰρῐσκω => [
            "αραρισκω",
        ],
        Πῠνθανομαι => [
            "πυνθανομαι",
        ],
        Ἁλῐσκομαι => [
            "αλισκομαι",
        ],
        Πᾰρᾰκελευομαι => [
            "παρακελευομαι",
        ],
        Δᾰμαζω => [
            "δαμαζω",
        ],
        Περθω => [
            "περθω",
        ],
    }
};

/// Per conjugation, the cells whose ending takes the circumflex when accented on
/// its last syllable (`θεοῦ`).
pub static CIRCUMFLEX: [Cow<'static, [u16]>; 206] = [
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
    ]), // Γῡροω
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
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ῥωομαι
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
        PERFECT_SUBJ_ACT_1_SG,
        PERFECT_SUBJ_ACT_2_SG,
        PERFECT_SUBJ_ACT_3_SG,
        INFINITIVE_PRES_ACT,
        INFINITIVE_FUT_ACT,
    ]), // Πᾰρῐστημῐ
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Πεμπω
    Cow::Borrowed(&[]), // Θωᾰω
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_ACT_1_SG,
        AORIST_SUBJ_ACT_2_SG,
        AORIST_SUBJ_ACT_3_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σημαινω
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
        FUTURE_IND_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Σειω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Αἰθω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Σκᾰνδᾰλῐζω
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
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG]), // Σῑνομαι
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
    Cow::Borrowed(&[]), // Δῐωκω
    Cow::Borrowed(&[]), // Πῠρσαινω
    Cow::Borrowed(&[
        AORIST_SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ὁμᾰρτεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζωννῡμῐ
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
    ]), // Χεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ζευγνῡμῐ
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
        SUBJ_ACT_1_SG,
        SUBJ_ACT_2_SG,
        SUBJ_ACT_3_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        IMPERFECT_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Νιστημῐ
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
    ]), // Προσκᾰλεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Δᾰπτω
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
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐπερχομαι
    Cow::Borrowed(&[
        FUTURE_IND_ACT_1_SG,
        FUTURE_IND_ACT_2_SG,
        FUTURE_IND_ACT_3_SG,
        FUTURE_IND_MID_2_SG,
        INFINITIVE_FUT_ACT,
        PARTICIPLE_FUT_ACT,
    ]), // Τελλω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Δῐᾰβαινω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Θρῠπτω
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
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Λῡω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἀλῠω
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
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βῐᾰζομαι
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
    ]), // Λᾰγοθηρεω
    Cow::Borrowed(&[IND_ACT_2_SG, SUBJ_ACT_1_SG, SUBJ_ACT_2_SG, SUBJ_ACT_3_SG]), // Σειμι
    Cow::Borrowed(&[]), // Κορινθιαζομαι
    Cow::Borrowed(&[]), // Λειβω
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
    Cow::Borrowed(&[FUTURE_IND_MID_2_SG]), // Περῐτρεχω
    Cow::Borrowed(&[]), // Εἰμῐ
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
    ]), // Βᾰθῠνω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Κολᾰπτω
    Cow::Borrowed(&[
        IMPERFECT_MID_2_SG,
        IMPERFECT_PASS_2_SG,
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
    Cow::Borrowed(&[]), // Ᾰϊω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Φρᾰζω
    Cow::Borrowed(&[]), // Ἡκω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Τρεπω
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
        INFINITIVE_PRES_ACT,
        PARTICIPLE_PRES_ACT,
    ]), // Κῠβισταω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Φλῡω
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
    ]), // Παιδεραστεω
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
    ]), // Θῡμῐαω
    Cow::Borrowed(&[]), // Λεγομαι
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
        AORIST_IMPERATIVE_MID_2_SG,
        INFINITIVE_AOR_ACT,
    ]), // Λλᾰμβᾰνω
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
    Cow::Borrowed(&[]), // Ἰαινω
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Ἐφᾰγον
    Cow::Borrowed(&[AORIST_IMPERATIVE_MID_2_SG, INFINITIVE_AOR_ACT]), // Εἰδον
    Cow::Borrowed(&[INFINITIVE_AOR_ACT]), // Πτᾰρνῠμαι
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
    Cow::Borrowed(&[]), // Αρχομαι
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
    ]), // Γυμνοω
    Cow::Borrowed(&[]), // Αισχυντεω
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
        SUBJ_MID_2_SG,
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Ἐπῐστᾰμαι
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
    Cow::Borrowed(&[]), // Προκειμαι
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
        IND_MID_2_SG,
        IND_PASS_2_SG,
        SUBJ_MID_2_SG,
        SUBJ_PASS_2_SG,
        PRESENT_IMPERATIVE_MID_2_SG,
        PRESENT_IMPERATIVE_PASS_2_SG,
    ]), // Διπλᾰσῐοομαι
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
    ]), // Τρωγλοδῠτεω
    Cow::Borrowed(&[
        AORIST_SUBJ_PASS_1_SG,
        AORIST_SUBJ_PASS_2_SG,
        AORIST_SUBJ_PASS_3_SG,
    ]), // Βᾰρβᾰροομαι
    Cow::Borrowed(&[]), // Εκῑᾰθον
    Cow::Borrowed(&[]), // Αμειβομαι
    Cow::Borrowed(&[]), // Ῐζᾰνω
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
