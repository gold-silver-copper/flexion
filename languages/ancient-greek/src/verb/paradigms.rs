//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~εω`, `ποιεω`: the stem and `εω`). A stem in two pieces (`~ῐ~ημῐ`, `πᾰρῐστημῐ`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `%`
//! is the first letter of the stem piece after it (reduplication: `%ε~σμαι`, of
//! `χρημᾰτῐζω`), as the copy laws in `laws.rs` change it. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ωˇ`: `σκᾰνδᾰλῐζω`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like ποιεω\"`: the slot's cells are `ποιεω`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `ind_act_1` (sg, du, pl)
/// `ind_act_2` (sg, du, pl)
/// `ind_act_3` (sg, du, pl)
/// `ind_mid_1` (sg, du, pl)
/// `ind_mid_2` (sg, du, pl)
/// `ind_mid_3` (sg, du, pl)
/// `ind_pass_1` (sg, du, pl)
/// `ind_pass_2` (sg, du, pl)
/// `ind_pass_3` (sg, du, pl)
/// `subj_act_1` (sg, du, pl)
/// `subj_act_2` (sg, du, pl)
/// `subj_act_3` (sg, du, pl)
/// `subj_mid_1` (sg, du, pl)
/// `subj_mid_2` (sg, du, pl)
/// `subj_mid_3` (sg, du, pl)
/// `subj_pass_1` (sg, du, pl)
/// `subj_pass_2` (sg, du, pl)
/// `subj_pass_3` (sg, du, pl)
/// `opt_act_1` (sg, du, pl)
/// `opt_act_2` (sg, du, pl)
/// `opt_act_3` (sg, du, pl)
/// `opt_mid_1` (sg, du, pl)
/// `opt_mid_2` (sg, du, pl)
/// `opt_mid_3` (sg, du, pl)
/// `opt_pass_1` (sg, du, pl)
/// `opt_pass_2` (sg, du, pl)
/// `opt_pass_3` (sg, du, pl)
/// `present_imperative_act_2` (sg, du, pl)
/// `present_imperative_act_3` (sg, du, pl)
/// `present_imperative_mid_2` (sg, du, pl)
/// `present_imperative_mid_3` (sg, du, pl)
/// `present_imperative_pass_2` (sg, du, pl)
/// `present_imperative_pass_3` (sg, du, pl)
/// `imperfect_act_1` (sg, du, pl)
/// `imperfect_act_2` (sg, du, pl)
/// `imperfect_act_3` (sg, du, pl)
/// `imperfect_mid_1` (sg, du, pl)
/// `imperfect_mid_2` (sg, du, pl)
/// `imperfect_mid_3` (sg, du, pl)
/// `imperfect_pass_1` (sg, du, pl)
/// `imperfect_pass_2` (sg, du, pl)
/// `imperfect_pass_3` (sg, du, pl)
/// `future_ind_act_1` (sg, du, pl)
/// `future_ind_act_2` (sg, du, pl)
/// `future_ind_act_3` (sg, du, pl)
/// `future_ind_mid_1` (sg, du, pl)
/// `future_ind_mid_2` (sg, du, pl)
/// `future_ind_mid_3` (sg, du, pl)
/// `future_ind_pass_1` (sg, du, pl)
/// `future_ind_pass_2` (sg, du, pl)
/// `future_ind_pass_3` (sg, du, pl)
/// `future_opt_act_1` (sg, du, pl)
/// `future_opt_act_2` (sg, du, pl)
/// `future_opt_act_3` (sg, du, pl)
/// `future_opt_mid_1` (sg, du, pl)
/// `future_opt_mid_2` (sg, du, pl)
/// `future_opt_mid_3` (sg, du, pl)
/// `future_opt_pass_1` (sg, du, pl)
/// `future_opt_pass_2` (sg, du, pl)
/// `future_opt_pass_3` (sg, du, pl)
/// `aorist_ind_act_1` (sg, du, pl)
/// `aorist_ind_act_2` (sg, du, pl)
/// `aorist_ind_act_3` (sg, du, pl)
/// `aorist_ind_mid_1` (sg, du, pl)
/// `aorist_ind_mid_2` (sg, du, pl)
/// `aorist_ind_mid_3` (sg, du, pl)
/// `aorist_ind_pass_1` (sg, du, pl)
/// `aorist_ind_pass_2` (sg, du, pl)
/// `aorist_ind_pass_3` (sg, du, pl)
/// `aorist_subj_act_1` (sg, du, pl)
/// `aorist_subj_act_2` (sg, du, pl)
/// `aorist_subj_act_3` (sg, du, pl)
/// `aorist_subj_mid_1` (sg, du, pl)
/// `aorist_subj_mid_2` (sg, du, pl)
/// `aorist_subj_mid_3` (sg, du, pl)
/// `aorist_subj_pass_1` (sg, du, pl)
/// `aorist_subj_pass_2` (sg, du, pl)
/// `aorist_subj_pass_3` (sg, du, pl)
/// `aorist_opt_act_1` (sg, du, pl)
/// `aorist_opt_act_2` (sg, du, pl)
/// `aorist_opt_act_3` (sg, du, pl)
/// `aorist_opt_mid_1` (sg, du, pl)
/// `aorist_opt_mid_2` (sg, du, pl)
/// `aorist_opt_mid_3` (sg, du, pl)
/// `aorist_opt_pass_1` (sg, du, pl)
/// `aorist_opt_pass_2` (sg, du, pl)
/// `aorist_opt_pass_3` (sg, du, pl)
/// `aorist_imperative_act_2` (sg, du, pl)
/// `aorist_imperative_act_3` (sg, du, pl)
/// `aorist_imperative_mid_2` (sg, du, pl)
/// `aorist_imperative_mid_3` (sg, du, pl)
/// `aorist_imperative_pass_2` (sg, du, pl)
/// `aorist_imperative_pass_3` (sg, du, pl)
/// `perfect_ind_act_1` (sg, du, pl)
/// `perfect_ind_act_2` (sg, du, pl)
/// `perfect_ind_act_3` (sg, du, pl)
/// `perfect_ind_mid_1` (sg, du, pl)
/// `perfect_ind_mid_2` (sg, du, pl)
/// `perfect_ind_mid_3` (sg, du, pl)
/// `perfect_ind_pass_1` (sg, du, pl)
/// `perfect_ind_pass_2` (sg, du, pl)
/// `perfect_ind_pass_3` (sg, du, pl)
/// `perfect_subj_act_1` (sg, du, pl)
/// `perfect_subj_act_2` (sg, du, pl)
/// `perfect_subj_act_3` (sg, du, pl)
/// `perfect_subj_mid_1` (sg, du, pl)
/// `perfect_subj_mid_2` (sg, du, pl)
/// `perfect_subj_mid_3` (sg, du, pl)
/// `perfect_subj_pass_1` (sg, du, pl)
/// `perfect_subj_pass_2` (sg, du, pl)
/// `perfect_subj_pass_3` (sg, du, pl)
/// `perfect_opt_act_1` (sg, du, pl)
/// `perfect_opt_act_2` (sg, du, pl)
/// `perfect_opt_act_3` (sg, du, pl)
/// `perfect_opt_mid_1` (sg, du, pl)
/// `perfect_opt_mid_2` (sg, du, pl)
/// `perfect_opt_mid_3` (sg, du, pl)
/// `perfect_opt_pass_1` (sg, du, pl)
/// `perfect_opt_pass_2` (sg, du, pl)
/// `perfect_opt_pass_3` (sg, du, pl)
/// `perfect_imperative_act_2` (sg, du, pl)
/// `perfect_imperative_act_3` (sg, du, pl)
/// `perfect_imperative_mid_2` (sg, du, pl)
/// `perfect_imperative_mid_3` (sg, du, pl)
/// `perfect_imperative_pass_2` (sg, du, pl)
/// `perfect_imperative_pass_3` (sg, du, pl)
/// `pluperfect_act_1` (sg, du, pl)
/// `pluperfect_act_2` (sg, du, pl)
/// `pluperfect_act_3` (sg, du, pl)
/// `pluperfect_mid_1` (sg, du, pl)
/// `pluperfect_mid_2` (sg, du, pl)
/// `pluperfect_mid_3` (sg, du, pl)
/// `pluperfect_pass_1` (sg, du, pl)
/// `pluperfect_pass_2` (sg, du, pl)
/// `pluperfect_pass_3` (sg, du, pl)
/// `future_perfect_ind_act_1` (sg, du, pl)
/// `future_perfect_ind_act_2` (sg, du, pl)
/// `future_perfect_ind_act_3` (sg, du, pl)
/// `future_perfect_ind_mid_1` (sg, du, pl)
/// `future_perfect_ind_mid_2` (sg, du, pl)
/// `future_perfect_ind_mid_3` (sg, du, pl)
/// `future_perfect_ind_pass_1` (sg, du, pl)
/// `future_perfect_ind_pass_2` (sg, du, pl)
/// `future_perfect_ind_pass_3` (sg, du, pl)
/// `future_perfect_opt_act_1` (sg, du, pl)
/// `future_perfect_opt_act_2` (sg, du, pl)
/// `future_perfect_opt_act_3` (sg, du, pl)
/// `future_perfect_opt_mid_1` (sg, du, pl)
/// `future_perfect_opt_mid_2` (sg, du, pl)
/// `future_perfect_opt_mid_3` (sg, du, pl)
/// `future_perfect_opt_pass_1` (sg, du, pl)
/// `future_perfect_opt_pass_2` (sg, du, pl)
/// `future_perfect_opt_pass_3` (sg, du, pl)
/// `infinitive_pres` (act, mid, pass)
/// `infinitive_fut` (act, mid, pass)
/// `infinitive_aor` (act, mid, pass)
/// `infinitive_perf` (act, mid, pass)
/// `infinitive_futp` (act, mid, pass)
/// `participle_pres` (act, mid, pass)
/// `participle_fut` (act, mid, pass)
/// `participle_aor` (act, mid, pass)
/// `participle_perf` (act, mid, pass)
/// `participle_futp` (act, mid, pass)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem imperfect: $s1:tt;)?
     $(stem future_ind_act_1_sg: $s2:tt;)?
     $(stem pass_: $s3:tt;)?
     $(stem aorist_ind_act_1_sg: $s4:tt;)?
     $(stem aorist_ind_pass_1_sg: $s5:tt;)?
     $(stem aorist_subj_act_1_sg: $s6:tt;)?
     $(stem pass: $s7:tt;)?
     $(stem perfect_ind_act_1_sg: $s8:tt;)?
     $(stem perfect_ind_mid_1_sg: $s9:tt;)?
     $(stem perfect_ind_mid_2_sg: $s10:tt;)?
     $(stem pluperfect_act: $s11:tt;)?
     $(stem pluperfect: $s12:tt;)?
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
        Paradigm {
            name: ::std::borrow::Cow::Borrowed($name),
            words: $words,
            lemma: ::std::borrow::Cow::Borrowed($lemma),
            parent: like!($($parent)?),
            reads: view!($($($view)?)?),
            inherent: ::std::borrow::Cow::Borrowed(&[]),
            table: ::std::borrow::Cow::Borrowed(concat!(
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
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
                $(flexion::cell!($s3),)? "\t",
                $(flexion::cell!($s4),)? "\t",
                $(flexion::cell!($s5),)? "\t",
                $(flexion::cell!($s6),)? "\t",
                $(flexion::cell!($s7),)? "\t",
                $(flexion::cell!($s8),)? "\t",
                $(flexion::cell!($s9),)? "\t",
                $(flexion::cell!($s10),)? "\t",
                $(flexion::cell!($s11),)? "\t",
                $(flexion::cell!($s12),)? "\t",
            )),
            affix: affix!($($($affix $(, $other, $letters)?)?)?),
        }
    };
}

/// The conjugation a conjugation is like, by its name.
macro_rules! like {
    () => {
        None
    };
    ($parent:ident) => {
        Some(Conjugation::$parent as u16)
    };
}

/// The cells a conjugation reads in the one it is like, by the view's name (see
/// the views below); none: the same cells.
macro_rules! view {
    () => {
        None
    };
    ($view:ident) => {
        Some(::std::borrow::Cow::Borrowed(&$view))
    };
}

/// What a conjugation adds after each pattern of the one it is like (`with "ˇ"`: `ˇ` after every pattern).
macro_rules! affix {
    () => {
        None
    };
    ($affix:literal) => {
        affix!($affix, $affix, "")
    };
    ($affix:literal, $other:literal, $letters:literal) => {
        Some(flexion::Affix {
            pattern: ::std::borrow::Cow::Borrowed($affix),
            other: ::std::borrow::Cow::Borrowed($other),
            letters: ::std::borrow::Cow::Borrowed($letters),
        })
    };
}

/// Every conjugation learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjugation {
    /// Like `ποιεω`: 205 words.
    Ποιεω,
    /// Like `μελλω`: 173 words.
    Μελλω,
    /// Like `βουλευω`: 118 words.
    Βουλευω,
    /// Like `γῡροω`: 87 words.
    Γῡροω,
    /// Like `χρημᾰτῐζω`: 67 words.
    Χρημᾰτῐζω,
    /// Like `ῥωομαι`: 55 words.
    Ῥωομαι,
    /// Like `σκοπεω`: 49 words.
    Σκοπεω,
    /// Like `φοιτᾰω`: 49 words.
    Φοιτᾰω,
    /// Like `δῐκᾰζω`: 37 words.
    Δῐκᾰζω,
    /// Like `τᾰσσω`: 36 words.
    Τᾰσσω,
    /// Like `πειρᾰζω`: 34 words.
    Πειρᾰζω,
    /// Like `ψηφῐζω`: 29 words.
    Ψηφῐζω,
    /// Like `ληγω`: 24 words.
    Ληγω,
    /// Like `στᾰζω`: 24 words.
    Στᾰζω,
    /// Like `νῑκαω`: 18 words.
    Νῑκαω,
    /// Like `ποικιλλω`: 17 words.
    Ποικιλλω,
    /// Like `πᾰρῐστημῐ`: 17 words.
    Πᾰρῐστημῐ,
    /// Like `πεμπω`: 17 words.
    Πεμπω,
    /// Like `θωᾰω`: 16 words.
    Θωᾰω,
    /// Like `σημαινω`: 16 words.
    Σημαινω,
    /// Like `ἡγεομαι`: 15 words.
    Ἡγεομαι,
    /// Like `πρεσβευω`: 15 words.
    Πρεσβευω,
    /// Like `σειω`: 15 words.
    Σειω,
    /// Like `μηκᾰομαι`: 14 words.
    Μηκᾰομαι,
    /// Like `πορσῡνω`: 14 words.
    Πορσῡνω,
    /// Like `εὐλογεω`: 13 words.
    Εὐλογεω,
    /// Like `αἰθω`: 13 words.
    Αἰθω,
    /// Like `σκᾰνδᾰλῐζω`: 12 words.
    Σκᾰνδᾰλῐζω,
    /// Like `χᾰλεπτω`: 12 words.
    Χᾰλεπτω,
    /// Like `λογῐζομαι`: 12 words.
    Λογῐζομαι,
    /// Like `σῑνομαι`: 12 words.
    Σῑνομαι,
    /// Like `στεινω`: 12 words.
    Στεινω,
    /// Like `δῐωκω`: 12 words.
    Δῐωκω,
    /// Like `πῠρσαινω`: 11 words.
    Πῠρσαινω,
    /// Like `ὁμᾰρτεω`: 11 words.
    Ὁμᾰρτεω,
    /// Like `ζωννῡμῐ`: 11 words.
    Ζωννῡμῐ,
    /// Like `χεω`: 11 words.
    Χεω,
    /// Like `ζευγνῡμῐ`: 10 words.
    Ζευγνῡμῐ,
    /// Like `σοφῐζω`: 10 words.
    Σοφῐζω,
    /// Like `σπευδω`: 10 words.
    Σπευδω,
    /// Like `βᾰδιζω`: 10 words.
    Βᾰδιζω,
    /// Like `χραω`: 9 words.
    Χραω,
    /// Like `νιστημῐ`: 9 words.
    Νιστημῐ,
    /// Like `βδᾰλλω`: 9 words.
    Βδᾰλλω,
    /// Like `ἐνᾰντῐοομαι`: 8 words.
    Ἐνᾰντῐοομαι,
    /// Like `πλᾰσσω`: 8 words.
    Πλᾰσσω,
    /// Like `ναιρεω`: 8 words.
    Ναιρεω,
    /// Like `προσκᾰλεω`: 8 words.
    Προσκᾰλεω,
    /// Like `δᾰπτω`: 8 words.
    Δᾰπτω,
    /// Like `νεμω`: 8 words.
    Νεμω,
    /// Like `ψῑλοω`: 7 words.
    Ψῑλοω,
    /// Like `ἐπερχομαι`: 7 words.
    Ἐπερχομαι,
    /// Like `τελλω`: 7 words.
    Τελλω,
    /// Like `δῐᾰβαινω`: 7 words.
    Δῐᾰβαινω,
    /// Like `φειδομαι`: 7 words.
    Φειδομαι,
    /// Like `πληττω`: 7 words.
    Πληττω,
    /// Like `εὐφραινω`: 6 words.
    Εὐφραινω,
    /// Like `θρῠπτω`: 6 words.
    Θρῠπτω,
    /// Like `πειρᾰω`: 6 words.
    Πειρᾰω,
    /// Like `δαινῡμῐ`: 6 words.
    Δαινῡμῐ,
    /// Like `περαινω`: 6 words.
    Περαινω,
    /// Like `λῡω`: 6 words.
    Λῡω,
    /// Like `ἀλῠω`: 6 words.
    Ἀλῠω,
    /// Like `ποιμαινω`: 6 words.
    Ποιμαινω,
    /// Like `βῐᾰζομαι`: 6 words.
    Βῐᾰζομαι,
    /// Like `μνημονευω`: 5 words.
    Μνημονευω,
    /// Like `τελεω`: 5 words.
    Τελεω,
    /// Like `μᾰρτῠρεω`: 5 words.
    Μᾰρτῠρεω,
    /// Like `μαχομαι`: 5 words.
    Μαχομαι,
    /// Like `λᾰγοθηρεω`: 5 words.
    Λᾰγοθηρεω,
    /// Like `σειμι`: 5 words.
    Σειμι,
    /// Like `κορινθιαζομαι`: 5 words.
    Κορινθιαζομαι,
    /// Like `λειβω`: 5 words.
    Λειβω,
    /// Like `δηλεομαι`: 5 words.
    Δηλεομαι,
    /// Like `κηδευω`: 5 words.
    Κηδευω,
    /// Like `θλαω`: 4 words.
    Θλαω,
    /// Like `μηκᾰομαι`: 4 words.
    Μηκᾰομαι2,
    /// Like `κτῐζω`: 4 words.
    Κτῐζω,
    /// Like `περῐτρεχω`: 4 words.
    Περῐτρεχω,
    /// Like `εἰμῐ`: 4 words.
    Εἰμῐ,
    /// Like `λοιπογρᾰφεω`: 4 words.
    Λοιπογρᾰφεω,
    /// Like `ψᾱω`: 4 words.
    Ψᾱω,
    /// Like `βᾰθῠνω`: 4 words.
    Βᾰθῠνω,
    /// Like `κολᾰπτω`: 4 words.
    Κολᾰπτω,
    /// Like `φῡρω`: 4 words.
    Φῡρω,
    /// Like `ᾰϊω`: 4 words.
    Ᾰϊω,
    /// Like `φρᾰζω`: 3 words.
    Φρᾰζω,
    /// Like `ἡκω`: 3 words.
    Ἡκω,
    /// Like `τρεπω`: 3 words.
    Τρεπω,
    /// Like `ἐργω`: 3 words.
    Ἐργω,
    /// Like `εὐλαβεομαι`: 3 words.
    Εὐλαβεομαι,
    /// Like `γρᾰφω`: 3 words.
    Γρᾰφω,
    /// Like `πῑαινω`: 3 words.
    Πῑαινω,
    /// Like `ἐρωτᾰω`: 3 words.
    Ἐρωτᾰω,
    /// Like `ἀνᾰζω`: 3 words.
    Ἀνᾰζω,
    /// Like `γελᾰω`: 3 words.
    Γελᾰω,
    /// Like `μᾰρνᾰμαι`: 3 words.
    Μᾰρνᾰμαι,
    /// Like `ἐπαινεω`: 3 words.
    Ἐπαινεω,
    /// Like `κῠβισταω`: 3 words.
    Κῠβισταω,
    /// Like `φλῡω`: 3 words.
    Φλῡω,
    /// Like `θλῑβω`: 3 words.
    Θλῑβω,
    /// Like `κᾰτεχω`: 3 words.
    Κᾰτεχω,
    /// Like `ἀφῐστημῐ`: 3 words.
    Ἀφῐστημῐ,
    /// Like `δρᾰσσομαι`: 3 words.
    Δρᾰσσομαι,
    /// Like `πᾰρᾰκᾰλεω`: 3 words.
    Πᾰρᾰκᾰλεω,
    /// Like `παιδεραστεω`: 3 words.
    Παιδεραστεω,
    /// Like `σταθμαω`: 3 words.
    Σταθμαω,
    /// Like `θῡμῐαω`: 3 words.
    Θῡμῐαω,
    /// Like `λεγομαι`: 3 words.
    Λεγομαι,
    /// Like `λλᾰμβᾰνω`: 3 words.
    Λλᾰμβᾰνω,
    /// Like `ερεω`: 3 words.
    Ερεω,
    /// Like `θρεομαι`: 3 words.
    Θρεομαι,
    /// Like `κηρῡσσω`: 3 words.
    Κηρῡσσω,
    /// Like `φᾰρμᾰσσω`: 2 words.
    Φᾰρμᾰσσω,
    /// Like `πλᾰναω`: 2 words.
    Πλᾰναω,
    /// Like `ἰαινω`: 2 words.
    Ἰαινω,
    /// Like `ἐφᾰγον`: 2 words.
    Ἐφᾰγον,
    /// Like `εἰδον`: 2 words.
    Εἰδον,
    /// Like `πτᾰρνῠμαι`: 2 words.
    Πτᾰρνῠμαι,
    /// Like `λαλαγεω`: 2 words.
    Λαλαγεω,
    /// Like `μετᾰκᾰλεω`: 2 words.
    Μετᾰκᾰλεω,
    /// Like `αρχομαι`: 2 words.
    Αρχομαι,
    /// Like `στερεω`: 1 word.
    Στερεω,
    /// Like `ὀτρῡνω`: 1 word.
    Ὀτρῡνω,
    /// Like `γυμνοω`: 1 word.
    Γυμνοω,
    /// Like `αισχυντεω`: 1 word.
    Αισχυντεω,
    /// Like `αἰσθᾰνομαι`: 1 word.
    Αἰσθᾰνομαι,
    /// Like `τρυπαω`: 1 word.
    Τρυπαω,
    /// Like `μειδᾰω`: 1 word.
    Μειδᾰω,
    /// Like `κᾰθημαι`: 1 word.
    Κᾰθημαι,
    /// Like `χρη`: 1 word.
    Χρη,
    /// Like `ἠλθον`: 1 word.
    Ἠλθον,
    /// Like `ἀρνυμαι`: 1 word.
    Ἀρνυμαι,
    /// Like `ἐπεφνον`: 1 word.
    Ἐπεφνον,
    /// Like `πεπνῡμαι`: 1 word.
    Πεπνῡμαι,
    /// Like `περνημῐ`: 1 word.
    Περνημῐ,
    /// Like `ἐπῐστᾰμαι`: 1 word.
    Ἐπῐστᾰμαι,
    /// Like `ἀρῐθμεω`: 1 word.
    Ἀρῐθμεω,
    /// Like `προκειμαι`: 1 word.
    Προκειμαι,
    /// Like `ἐπισευω`: 1 word.
    Ἐπισευω,
    /// Like `δειμᾰτοω`: 1 word.
    Δειμᾰτοω,
    /// Like `κορυσσω`: 1 word.
    Κορυσσω,
    /// Like `κεκᾰδον`: 1 word.
    Κεκᾰδον,
    /// Like `ἀπιστεω`: 1 word.
    Ἀπιστεω,
    /// Like `χᾰριζω`: 1 word.
    Χᾰριζω,
    /// Like `τελεθω`: 1 word.
    Τελεθω,
    /// Like `φθιω`: 1 word.
    Φθιω,
    /// Like `οικειοομαι`: 1 word.
    Οικειοομαι,
    /// Like `συγκᾰκουργεω`: 1 word.
    Συγκᾰκουργεω,
    /// Like `γεγονοι`: 1 word.
    Γεγονοι,
    /// Like `γεγενησαι`: 1 word.
    Γεγενησαι,
    /// Like `γεγενηται`: 1 word.
    Γεγενηται,
    /// Like `γεγενησθω`: 1 word.
    Γεγενησθω,
    /// Like `γεγενησο`: 1 word.
    Γεγενησο,
    /// Like `γεγενησθον`: 1 word.
    Γεγενησθον,
    /// Like `γεγενησθων`: 1 word.
    Γεγενησθων,
    /// Like `γεγενηνται`: 1 word.
    Γεγενηνται,
    /// Like `γεγενησθε`: 1 word.
    Γεγενησθε,
    /// Like `γεγενημεθα`: 1 word.
    Γεγενημεθα,
    /// Like `τεθνηκας`: 1 word.
    Τεθνηκας,
    /// Like `τεθνηκῃ`: 1 word.
    Τεθνηκῃ,
    /// Like `τεθνηκοι`: 1 word.
    Τεθνηκοι,
    /// Like `τεθνηκοιη`: 1 word.
    Τεθνηκοιη,
    /// Like `τεθνηκοιμι`: 1 word.
    Τεθνηκοιμι,
    /// Like `τεθνηκοιην`: 1 word.
    Τεθνηκοιην,
    /// Like `τεθνηκοις`: 1 word.
    Τεθνηκοις,
    /// Like `τεθνηκοιης`: 1 word.
    Τεθνηκοιης,
    /// Like `τεθνηκῃς`: 1 word.
    Τεθνηκῃς,
    /// Like `τεθνηκετω`: 1 word.
    Τεθνηκετω,
    /// Like `τεθνηκαμεν`: 1 word.
    Τεθνηκαμεν,
    /// Like `τεθνηκωμεν`: 1 word.
    Τεθνηκωμεν,
    /// Like `τεθνηκοιμεν`: 1 word.
    Τεθνηκοιμεν,
    /// Like `τεθνηκατε`: 1 word.
    Τεθνηκατε,
    /// Like `τεθνηκητε`: 1 word.
    Τεθνηκητε,
    /// Like `τεθνηκοιτε`: 1 word.
    Τεθνηκοιτε,
    /// Like `τεθνηκετε`: 1 word.
    Τεθνηκετε,
    /// Like `τεθνηκασι`: 1 word.
    Τεθνηκασι,
    /// Like `τεθνηκασιν`: 1 word.
    Τεθνηκασιν,
    /// Like `τεθνηκωσι`: 1 word.
    Τεθνηκωσι,
    /// Like `τεθνηκωσιν`: 1 word.
    Τεθνηκωσιν,
    /// Like `τεθνηκοιεν`: 1 word.
    Τεθνηκοιεν,
    /// Like `τεθνηκοντων`: 1 word.
    Τεθνηκοντων,
    /// Like `τεθνηκατον`: 1 word.
    Τεθνηκατον,
    /// Like `τεθνηκητον`: 1 word.
    Τεθνηκητον,
    /// Like `τεθνηκοιτον`: 1 word.
    Τεθνηκοιτον,
    /// Like `τεθνηκοιτην`: 1 word.
    Τεθνηκοιτην,
    /// Like `τεθνηκετον`: 1 word.
    Τεθνηκετον,
    /// Like `τεθνηκετων`: 1 word.
    Τεθνηκετων,
    /// Like `κιδνᾰμαι`: 1 word.
    Κιδνᾰμαι,
    /// Like `κολυμβαω`: 1 word.
    Κολυμβαω,
    /// Like `δῐκειν`: 1 word.
    Δῐκειν,
    /// Like `διπλᾰσῐοομαι`: 1 word.
    Διπλᾰσῐοομαι,
    /// Like `λαλαχευομαι`: 1 word.
    Λαλαχευομαι,
    /// Like `μικρογρᾰφεω`: 1 word.
    Μικρογρᾰφεω,
    /// Like `λῐνοστᾰτεω`: 1 word.
    Λῐνοστᾰτεω,
    /// Like `ἀδησᾰ`: 1 word.
    Ἀδησᾰ,
    /// Like `ἰχᾰνᾰω`: 1 word.
    Ἰχᾰνᾰω,
    /// Like `μᾰστῐγοω`: 1 word.
    Μᾰστῐγοω,
    /// Like `τρωγλοδῠτεω`: 1 word.
    Τρωγλοδῠτεω,
    /// Like `βᾰρβᾰροομαι`: 1 word.
    Βᾰρβᾰροομαι,
    /// Like `εκῑᾰθον`: 1 word.
    Εκῑᾰθον,
    /// Like `αμειβομαι`: 1 word.
    Αμειβομαι,
    /// Like `ῐζᾰνω`: 1 word.
    Ῐζᾰνω,
    /// Like `δειδῐᾰ`: 1 word.
    Δειδῐᾰ,
    /// Like `λανθανομαι`: 1 word.
    Λανθανομαι,
    /// Like `τρᾰπω`: 1 word.
    Τρᾰπω,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 206] = [
        Conjugation::Ποιεω,
        Conjugation::Μελλω,
        Conjugation::Βουλευω,
        Conjugation::Γῡροω,
        Conjugation::Χρημᾰτῐζω,
        Conjugation::Ῥωομαι,
        Conjugation::Σκοπεω,
        Conjugation::Φοιτᾰω,
        Conjugation::Δῐκᾰζω,
        Conjugation::Τᾰσσω,
        Conjugation::Πειρᾰζω,
        Conjugation::Ψηφῐζω,
        Conjugation::Ληγω,
        Conjugation::Στᾰζω,
        Conjugation::Νῑκαω,
        Conjugation::Ποικιλλω,
        Conjugation::Πᾰρῐστημῐ,
        Conjugation::Πεμπω,
        Conjugation::Θωᾰω,
        Conjugation::Σημαινω,
        Conjugation::Ἡγεομαι,
        Conjugation::Πρεσβευω,
        Conjugation::Σειω,
        Conjugation::Μηκᾰομαι,
        Conjugation::Πορσῡνω,
        Conjugation::Εὐλογεω,
        Conjugation::Αἰθω,
        Conjugation::Σκᾰνδᾰλῐζω,
        Conjugation::Χᾰλεπτω,
        Conjugation::Λογῐζομαι,
        Conjugation::Σῑνομαι,
        Conjugation::Στεινω,
        Conjugation::Δῐωκω,
        Conjugation::Πῠρσαινω,
        Conjugation::Ὁμᾰρτεω,
        Conjugation::Ζωννῡμῐ,
        Conjugation::Χεω,
        Conjugation::Ζευγνῡμῐ,
        Conjugation::Σοφῐζω,
        Conjugation::Σπευδω,
        Conjugation::Βᾰδιζω,
        Conjugation::Χραω,
        Conjugation::Νιστημῐ,
        Conjugation::Βδᾰλλω,
        Conjugation::Ἐνᾰντῐοομαι,
        Conjugation::Πλᾰσσω,
        Conjugation::Ναιρεω,
        Conjugation::Προσκᾰλεω,
        Conjugation::Δᾰπτω,
        Conjugation::Νεμω,
        Conjugation::Ψῑλοω,
        Conjugation::Ἐπερχομαι,
        Conjugation::Τελλω,
        Conjugation::Δῐᾰβαινω,
        Conjugation::Φειδομαι,
        Conjugation::Πληττω,
        Conjugation::Εὐφραινω,
        Conjugation::Θρῠπτω,
        Conjugation::Πειρᾰω,
        Conjugation::Δαινῡμῐ,
        Conjugation::Περαινω,
        Conjugation::Λῡω,
        Conjugation::Ἀλῠω,
        Conjugation::Ποιμαινω,
        Conjugation::Βῐᾰζομαι,
        Conjugation::Μνημονευω,
        Conjugation::Τελεω,
        Conjugation::Μᾰρτῠρεω,
        Conjugation::Μαχομαι,
        Conjugation::Λᾰγοθηρεω,
        Conjugation::Σειμι,
        Conjugation::Κορινθιαζομαι,
        Conjugation::Λειβω,
        Conjugation::Δηλεομαι,
        Conjugation::Κηδευω,
        Conjugation::Θλαω,
        Conjugation::Μηκᾰομαι2,
        Conjugation::Κτῐζω,
        Conjugation::Περῐτρεχω,
        Conjugation::Εἰμῐ,
        Conjugation::Λοιπογρᾰφεω,
        Conjugation::Ψᾱω,
        Conjugation::Βᾰθῠνω,
        Conjugation::Κολᾰπτω,
        Conjugation::Φῡρω,
        Conjugation::Ᾰϊω,
        Conjugation::Φρᾰζω,
        Conjugation::Ἡκω,
        Conjugation::Τρεπω,
        Conjugation::Ἐργω,
        Conjugation::Εὐλαβεομαι,
        Conjugation::Γρᾰφω,
        Conjugation::Πῑαινω,
        Conjugation::Ἐρωτᾰω,
        Conjugation::Ἀνᾰζω,
        Conjugation::Γελᾰω,
        Conjugation::Μᾰρνᾰμαι,
        Conjugation::Ἐπαινεω,
        Conjugation::Κῠβισταω,
        Conjugation::Φλῡω,
        Conjugation::Θλῑβω,
        Conjugation::Κᾰτεχω,
        Conjugation::Ἀφῐστημῐ,
        Conjugation::Δρᾰσσομαι,
        Conjugation::Πᾰρᾰκᾰλεω,
        Conjugation::Παιδεραστεω,
        Conjugation::Σταθμαω,
        Conjugation::Θῡμῐαω,
        Conjugation::Λεγομαι,
        Conjugation::Λλᾰμβᾰνω,
        Conjugation::Ερεω,
        Conjugation::Θρεομαι,
        Conjugation::Κηρῡσσω,
        Conjugation::Φᾰρμᾰσσω,
        Conjugation::Πλᾰναω,
        Conjugation::Ἰαινω,
        Conjugation::Ἐφᾰγον,
        Conjugation::Εἰδον,
        Conjugation::Πτᾰρνῠμαι,
        Conjugation::Λαλαγεω,
        Conjugation::Μετᾰκᾰλεω,
        Conjugation::Αρχομαι,
        Conjugation::Στερεω,
        Conjugation::Ὀτρῡνω,
        Conjugation::Γυμνοω,
        Conjugation::Αισχυντεω,
        Conjugation::Αἰσθᾰνομαι,
        Conjugation::Τρυπαω,
        Conjugation::Μειδᾰω,
        Conjugation::Κᾰθημαι,
        Conjugation::Χρη,
        Conjugation::Ἠλθον,
        Conjugation::Ἀρνυμαι,
        Conjugation::Ἐπεφνον,
        Conjugation::Πεπνῡμαι,
        Conjugation::Περνημῐ,
        Conjugation::Ἐπῐστᾰμαι,
        Conjugation::Ἀρῐθμεω,
        Conjugation::Προκειμαι,
        Conjugation::Ἐπισευω,
        Conjugation::Δειμᾰτοω,
        Conjugation::Κορυσσω,
        Conjugation::Κεκᾰδον,
        Conjugation::Ἀπιστεω,
        Conjugation::Χᾰριζω,
        Conjugation::Τελεθω,
        Conjugation::Φθιω,
        Conjugation::Οικειοομαι,
        Conjugation::Συγκᾰκουργεω,
        Conjugation::Γεγονοι,
        Conjugation::Γεγενησαι,
        Conjugation::Γεγενηται,
        Conjugation::Γεγενησθω,
        Conjugation::Γεγενησο,
        Conjugation::Γεγενησθον,
        Conjugation::Γεγενησθων,
        Conjugation::Γεγενηνται,
        Conjugation::Γεγενησθε,
        Conjugation::Γεγενημεθα,
        Conjugation::Τεθνηκας,
        Conjugation::Τεθνηκῃ,
        Conjugation::Τεθνηκοι,
        Conjugation::Τεθνηκοιη,
        Conjugation::Τεθνηκοιμι,
        Conjugation::Τεθνηκοιην,
        Conjugation::Τεθνηκοις,
        Conjugation::Τεθνηκοιης,
        Conjugation::Τεθνηκῃς,
        Conjugation::Τεθνηκετω,
        Conjugation::Τεθνηκαμεν,
        Conjugation::Τεθνηκωμεν,
        Conjugation::Τεθνηκοιμεν,
        Conjugation::Τεθνηκατε,
        Conjugation::Τεθνηκητε,
        Conjugation::Τεθνηκοιτε,
        Conjugation::Τεθνηκετε,
        Conjugation::Τεθνηκασι,
        Conjugation::Τεθνηκασιν,
        Conjugation::Τεθνηκωσι,
        Conjugation::Τεθνηκωσιν,
        Conjugation::Τεθνηκοιεν,
        Conjugation::Τεθνηκοντων,
        Conjugation::Τεθνηκατον,
        Conjugation::Τεθνηκητον,
        Conjugation::Τεθνηκοιτον,
        Conjugation::Τεθνηκοιτην,
        Conjugation::Τεθνηκετον,
        Conjugation::Τεθνηκετων,
        Conjugation::Κιδνᾰμαι,
        Conjugation::Κολυμβαω,
        Conjugation::Δῐκειν,
        Conjugation::Διπλᾰσῐοομαι,
        Conjugation::Λαλαχευομαι,
        Conjugation::Μικρογρᾰφεω,
        Conjugation::Λῐνοστᾰτεω,
        Conjugation::Ἀδησᾰ,
        Conjugation::Ἰχᾰνᾰω,
        Conjugation::Μᾰστῐγοω,
        Conjugation::Τρωγλοδῠτεω,
        Conjugation::Βᾰρβᾰροομαι,
        Conjugation::Εκῑᾰθον,
        Conjugation::Αμειβομαι,
        Conjugation::Ῐζᾰνω,
        Conjugation::Δειδῐᾰ,
        Conjugation::Λανθανομαι,
        Conjugation::Τρᾰπω,
    ];

    /// Its table.
    pub fn paradigm(self) -> Option<&'static Paradigm<'static>> {
        CONJUGATIONS.get(self as usize)
    }
}

impl flexion::Label for Conjugation {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

pub(super) static CONJUGATIONS: [Paradigm<'static>; 206] = [
    // Ποιεω: 205 words (φοβεω, βλασφημεω, γᾰμεω, μῑσεω, διακονεω, ποιεω).
    conjugation!("ποιεω", 205, "~εω";
    stem lemma: "~- like ποιεω";
    stem imperfect: "~- like ποιεω";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem pass_: "~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ποιεω";
    stem pass: "~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~η- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ησ- like ποιεω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Μελλω: 173 words (θελω, τῠγχᾰνω, δῐδᾰσκω, πῑνω, εὑρῐσκω, κᾰθαιρω). Like Ποιεω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("μελλω", 173, "~ω", like Ποιεω;
    stem lemma: "~- like ἐχω";
    stem imperfect: "~- like ἐχω";
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~η- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_act_2: _, _, derived;
    opt_act_3: _, _, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    ),
    // Βουλευω: 118 words (θερᾰπευω, ψῡχω, ἀρχω, νηστευω, βρεχω, κρῑνω). Like Μελλω, except in 82 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("βουλευω", 118, "~ω", like Μελλω;
    stem lemma: "~- like βουλευω";
    stem imperfect: "~- like βουλευω";
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pass_: "~θησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~θητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~σ- like ποιεω";
    stem pass: "~θ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like ποιεω";
    stem perfect_ind_mid_2_sg: "~σ- like βουλευω";
    stem pluperfect_act: "~κειν- like ποιεω";
    stem pluperfect: "~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Γῡροω: 87 words (ὁμοιοω, μορφοω, ἱδροω, ζηλοω, ναρκοω, κοινοω). Like Βουλευω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("γῡροω", 87, "~οω", like Βουλευω;
    stem lemma: "~- like γῡροω";
    stem imperfect: "~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ωσ- like ποιεω";
    stem pass_: "~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ωσ- like ποιεω";
    stem pass: "~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ωκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ω- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ωσ- like βουλευω";
    stem pluperfect_act: "~ωκειν- like ποιεω";
    stem pluperfect: "~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Χρημᾰτῐζω: 67 words (κᾰθᾰρῐζω, ψηφῐζω, κᾰπνῐζω, φενᾱκῐζω, ἁρμοζω, γεμῐζω). Like Βουλευω, except in 53 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("χρημᾰτῐζω", 67, "~ζω", like Βουλευω;
    stem lemma: "~ζ- like βουλευω";
    stem imperfect: "~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~- like χρημᾰτῐζω";
    stem pass_: "~σθησ- like χρημᾰτῐζω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~σμαι", _, _;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~δᾰται";
    perfect_ind_pass_1: _, _, "%ε~σμεθᾰ";
    perfect_subj_mid_1: _, _, "%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~σμένος ᾖς", "%ε~σμένω ἦτον", "%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "%ε~σμένος ᾖ", _, "%ε~σμένοι ὦσῐ|%ε~σμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~σμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~σμένος εἴην", _, "%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~σμένος εἴης", "%ε~σμένω εἴητον", "%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "%ε~σμένος εἴη", "%ε~σμένω εἰήτην", "%ε~σμένοι εἴησᾰν";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    participle_perf: _, _, "%ε~σμενος";
    ),
    // Ῥωομαι: 55 words (ἐρχομαι, γεινομαι, γῐγνομαι, δεχομαι, δερκομαι, μᾰντευομαι). Like Βουλευω, except in 109 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ῥωομαι", 55, "~ομαι", like Βουλευω;
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~σ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~- like ἐχω";
    ind_act_1: "~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_2: "~ῃ", _, _;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_2: "~ῃ", _, _;
    subj_pass_2: "~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, derived, derived;
    aorist_opt_act_3: derived, derived, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_act_2: derived, derived, _;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    infinitive_perf: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Σκοπεω: 49 words (ἀγᾰθοποιεω, εὐχᾰρῐστεω, ἀγνοεω, ἑτεροζῠγεω, οἰκεω, ὑλακτεω). Like Ποιεω, except in 51 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, ….
    conjugation!("σκοπεω", 49, "~εω", like Ποιεω;
    stem pass_: "~ηθησ- like χρημᾰτῐζω";
    stem perfect_ind_act_1_sg: "~ηκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~η- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~ησ- like σκοπεω";
    stem pluperfect_act: "~ηκ- like σκοπεω";
    stem pluperfect: "~η- like σκοπεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Φοιτᾰω: 49 words (ἀγᾰπᾰω, γεννᾰω, κῠβερνᾰω, σῑγᾰω, κᾰκκᾰω, μᾰδᾰω). Like Μελλω, except in 31 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("φοιτᾰω", 49, "~ᾰω", like Μελλω;
    stem lemma: "~- like φοιτᾰω";
    stem imperfect: "~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Δῐκᾰζω: 37 words (πυρρᾰζω, βᾰπτῐζω, δᾰμαζω, γογγῠζω, δοκιμᾰζω, ἑρπῠζω). Like Χρημᾰτῐζω, except in 57 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("δῐκᾰζω", 37, "~ζω", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~σ- like ποιεω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, _, "%ε~σμένοι ὦσῐ";
    perfect_opt_act_1: derived, _, _;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Τᾰσσω: 36 words (ἀμᾰρῠσσω, ἀϊσσω, πλησσω, τᾰσσω, μᾰσσω, φῠλᾰσσω). Like Ῥωομαι, except in 70 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("τᾰσσω", 36, "~σσω", like Ῥωομαι;
    stem lemma: "~σσ- like βουλευω";
    stem imperfect: "~σσ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem pass_: "~χθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~χθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~χθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like ἐχω";
    stem pluperfect_act: "~χειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~γμαι", _, _;
    perfect_ind_mid_2: "%ε~ξαι", "%ε~χθον", _;
    perfect_ind_mid_3: "%ε~κται", _, "%ε~γᾰται";
    perfect_ind_pass_1: _, _, "%ε~γμεθᾰ";
    perfect_ind_pass_2: _, _, "%ε~χθε";
    perfect_subj_mid_1: _, _, "%ε~γμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~γμένος ᾖς", "%ε~γμένω ἦτον", "%ε~γμένοι ἦτε";
    perfect_subj_mid_3: "%ε~γμένος ᾖ", _, "%ε~γμένοι ὦσῐ";
    perfect_subj_pass_1: "%ε~γμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~γμένος εἴην", _, "%ε~γμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~γμένος εἴης", "%ε~γμένω εἴητον", "%ε~γμένοι εἴητε";
    perfect_opt_mid_3: "%ε~γμένος εἴη", "%ε~γμένω εἰήτην", "%ε~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: "%ε~ξο", _, "%ε~χθε";
    perfect_imperative_mid_3: _, _, "%ε~χθων";
    perfect_imperative_pass_2: _, _, "%ε~χθε";
    perfect_imperative_pass_3: "%ε~χθω", "%ε~χθων", "%ε~χθων";
    pluperfect_mid_1: _, _, "ἐ%ε~γμεθᾰ";
    pluperfect_mid_2: "ἐ%ε~ξο", "ἐ%ε~χθον", _;
    pluperfect_mid_3: "ἐ%ε~κτο", _, "ἐ%ε~γᾰτο";
    pluperfect_pass_1: "ἐ%ε~γμην", _, _;
    pluperfect_pass_2: _, _, "ἐ%ε~χθε";
    pluperfect_pass_3: _, "ἐ%ε~χθην", _;
    infinitive_perf: _, "%ε~χθαι", _;
    participle_perf: _, _, "%ε~γμενος";
    ),
    // Πειρᾰζω: 34 words (ὀνομᾰζω, σχεδῐᾰζω, πᾰρουσῐᾰζω, κτῐζω, πλεονᾰζω, γυμνᾰζω). Like Χρημᾰτῐζω, except in 9 cells: future_ind_act_3 du, future_ind_mid_3 du, future_opt_act_2 pl, future_opt_act_3 pl, pluperfect_pass_1 pl, pluperfect_pass_2 sg, ….
    conjugation!("πειρᾰζω", 34, "~ζω", like Χρημᾰτῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like πειρᾰζω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ψηφῐζω: 29 words (γνωρῐζω, ὁρῐζω, ἀρχαϊζω, ἐγγῐζω, ἐλπῐζω, ἁγῐζω). Like Χρημᾰτῐζω, except in 33 cells: perfect_ind_mid_1 sg, perfect_ind_mid_3 sg, perfect_ind_mid_3 du, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, perfect_ind_pass_2 sg, ….
    conjugation!("ψηφῐζω", 29, "~ζω", like Χρημᾰτῐζω;
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~σ- like σκοπεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like πειρᾰζω";
    perfect_ind_mid_1: "ἐ~σμαι", _, _;
    perfect_ind_mid_3: "ἐ~σται", derived, "ἐ~δᾰται";
    perfect_ind_pass_1: _, _, "ἐ~σμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_mid_1: _, _, "ἐ~σμένοι ὦμεν";
    perfect_subj_mid_2: "ἐ~σμένος ᾖς", "ἐ~σμένω ἦτον", "ἐ~σμένοι ἦτε";
    perfect_subj_mid_3: "ἐ~σμένος ᾖ", _, "ἐ~σμένοι ὦσῐ|ἐ~σμένοι ὦσῐν";
    perfect_subj_pass_1: "ἐ~σμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐ~σμένος εἴην", _, "ἐ~σμένοι εἴημεν";
    perfect_opt_mid_2: "ἐ~σμένος εἴης", "ἐ~σμένω εἴητον", "ἐ~σμένοι εἴητε";
    perfect_opt_mid_3: "ἐ~σμένος εἴη", "ἐ~σμένω εἰήτην", "ἐ~σμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "ἐ~σμενος";
    ),
    // Ληγω: 24 words (ἀγω, λεγω, τρωγω, φλεγω, ἀμελγω, φωγω). Like Τᾰσσω, except in 56 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ληγω", 24, "~γω", like Τᾰσσω;
    stem lemma: "~γ- like βᾰπτῐζω";
    stem imperfect: "~γ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: derived, _, _;
    ),
    // Στᾰζω: 24 words (βᾰζω, ἐλελῐζω, εὐᾱζω, κρᾱζω, στῐζω, σφυζω). Like Ληγω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("στᾰζω", 24, "~ζω", like Ληγω;
    stem lemma: "~ζ- like ἐχω";
    stem imperfect: "~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like στηρῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἐ~γμαι", _, _;
    perfect_ind_mid_2: "ἐ~ξαι", "ἐ~χθον", _;
    perfect_ind_mid_3: "ἐ~κται", _, "ἐ~γᾰται";
    perfect_ind_pass_1: _, _, "ἐ~γμεθᾰ";
    perfect_ind_pass_2: _, _, "ἐ~χθε";
    perfect_subj_mid_1: _, _, "ἐ~γμένοι ὦμεν";
    perfect_subj_mid_2: "ἐ~γμένος ᾖς", "ἐ~γμένω ἦτον", "ἐ~γμένοι ἦτε";
    perfect_subj_mid_3: "ἐ~γμένος ᾖ", _, "ἐ~γμένοι ὦσῐ";
    perfect_subj_pass_1: "ἐ~γμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐ~γμένος εἴην", _, "ἐ~γμένοι εἴημεν";
    perfect_opt_mid_2: "ἐ~γμένος εἴης", "ἐ~γμένω εἴητον", "ἐ~γμένοι εἴητε";
    perfect_opt_mid_3: "ἐ~γμένος εἴη", "ἐ~γμένω εἰήτην", "ἐ~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐ~ξο", _, "ἐ~χθε";
    perfect_imperative_mid_3: _, _, "ἐ~χθων";
    perfect_imperative_pass_2: _, _, "ἐ~χθε";
    perfect_imperative_pass_3: "ἐ~χθω", "ἐ~χθων", "ἐ~χθων";
    infinitive_perf: _, "ἐ~χθαι", _;
    participle_perf: _, _, "ἐ~γμενος";
    ),
    // Νῑκαω: 18 words (νῑκαω, λικμαω, ὀργαω, κρεμαω, κομαω, νωμαω). Like Φοιτᾰω, except in 28 cells: pluperfect_act_1 sg, pluperfect_mid_1 pl, pluperfect_mid_2 sg, pluperfect_mid_2 du, pluperfect_mid_3 sg, pluperfect_mid_3 pl, ….
    conjugation!("νῑκαω", 18, "~αω", like Φοιτᾰω;
    stem pass_: "~ηθησ- like χρημᾰτῐζω";
    stem pass: "~ηθ- like ποιεω";
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Ποικιλλω: 17 words (ὑω, εὑω, ἐλπω, ἐρδω, ἑλκῠω, αὐω). Like Βουλευω, except in 92 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ποικιλλω", 17, "~ω", like Βουλευω;
    stem lemma: "~- like ἐχω";
    stem imperfect: "~- like ἐλπω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem pass_: "~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~σ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~σ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~σθητον", _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: derived, _, derived;
    ),
    // Πᾰρῐστημῐ: 17 words (ἐξῐστημῐ, τῐθημῐ, πῐμπλημῐ, πᾰρῐστημῐ, ἀνῐστημῐ, ἐπῐτῐθημῐ).
    conjugation!("πᾰρῐστημῐ", 17, "~ῐ~ημῐ";
    stem imperfect: "~ῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass_: "~ᾰ~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass: "~ᾰ~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ε~ᾰκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~ε~ᾰ- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~ε~- like ἀνῐστημῐ";
    stem pluperfect: "~ε~ᾰ- like ἀνῐστημῐ";
    ind_act_1: "~ῐ~ημῐ", _, "~ῐ~ᾰμεν";
    ind_act_2: "~ῐ~ης", "~ῐ~ᾰτον", _;
    ind_act_3: "~ῐ~ησῐ", _, "~ῐ~ᾱσῐ";
    ind_mid_1: "~ῐ~ᾰμαι", _, "~ῐ~ᾰμεθᾰ";
    ind_mid_2: "~ῐ~ᾰσαι", _, _;
    ind_mid_3: _, "~ῐ~ᾰσθον", _;
    ind_pass_2: _, "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    ind_pass_3: "~ῐ~ᾰται", "~ῐ~ᾰσθον", "~ῐ~ᾰνται";
    subj_act_1: "~ῐ~ω", _, "~ῐ~ωμεν";
    subj_act_2: "~ῐ~ῃς", _, _;
    subj_act_3: "~ῐ~ῃ", "~ῐ~ητον", "~ῐ~ωσῐ";
    subj_mid_1: "~ῐ~ωμαι", _, _;
    subj_mid_2: _, "~ῐ~ησθον", _;
    subj_pass_1: _, _, "~ῐ~ωμεθᾰ";
    subj_pass_2: _, _, "~ῐ~ησθε";
    subj_pass_3: "~ῐ~ηται", _, "~ῐ~ωνται";
    opt_act_1: "~ῐ~αιην", _, "~ῐ~αιμεν";
    opt_act_2: "~ῐ~αιης", "~ῐ~αιτον", _;
    opt_act_3: "~ῐ~αιη", "~ῐ~αιτην", _;
    opt_mid_1: "~ῐ~αιμην", _, "~ῐ~αιμεθᾰ";
    opt_mid_2: "~ῐ~αιο", _, "~ῐ~αισθε";
    opt_mid_3: "~ῐ~αιτο", "~ῐ~αισθην", "~ῐ~αιντο";
    opt_pass_2: _, "~ῐ~αισθον", _;
    present_imperative_act_2: "~ῐ~η", _, "~ῐ~ᾰτε";
    present_imperative_act_3: _, _, "~ῐ~ᾰντων";
    present_imperative_mid_2: "~ῐ~ᾰσο", "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    present_imperative_mid_3: _, _, "~ῐ~ᾰσθων";
    present_imperative_pass_2: _, "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    present_imperative_pass_3: "~ῐ~ᾰσθω", "~ῐ~ᾰσθων", "~ῐ~ᾰσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~ε~ᾰθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ε~ᾰκειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_act_1: "~ε~ηξω", _, "~ε~ηξομεν";
    future_perfect_ind_act_2: "~ε~ηξεις", "~ε~ηξετον", "~ε~ηξετε";
    future_perfect_ind_act_3: "~ε~ηξει", _, "~ε~ηξουσῐ";
    future_perfect_ind_pass_1: derived, _, _;
    future_perfect_opt_act_1: "~ε~ηξοιμῐ", _, "~ε~ηξοιμεν";
    future_perfect_opt_act_2: "~ε~ηξοις", "~ε~ηξοιτον", "~ε~ηξοιτε";
    future_perfect_opt_act_3: "~ε~ηξοι", "~ε~ηξοιτην", "~ε~ηξοιεν";
    infinitive_pres: "~ῐ~ᾰναι", _, "~ῐ~ᾰσθαι";
    infinitive_perf: _, _, derived;
    infinitive_futp: "~ε~ηξειν", _, _;
    participle_pres: "~ῐ~ᾱς", _, "~ῐ~ᾰμενος";
    participle_futp: "~ε~ηξων", _, _;
    ),
    // Πεμπω: 17 words (λᾰμπω, βλεπω, ἐρειπω, λειπω, ἑρπω, πεμπω). Like Πᾰρῐστημῐ, except in 103 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πεμπω", 17, "~~πω", like Πᾰρῐστημῐ;
    stem lemma: "~~π- like βᾰπτῐζω";
    stem imperfect: "~~π- like ἐχω";
    stem future_ind_act_1_sg: "~~ψ- like ἐχω";
    stem pass_: "~~φθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~~φθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~~ψ- like ἐχω";
    stem pass: "~~φθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~πο~φ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~~- like πεμπω";
    stem perfect_ind_mid_2_sg: "~~- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἐ~πο~φειν", _, _;
    pluperfect_mid_1: _, _, "ἐ%ε~~μεθᾰ";
    pluperfect_mid_2: "ἐ%ε~~ψο", "ἐ%ε~~φθον", _;
    pluperfect_mid_3: "ἐ%ε~~πτο", _, "ἐ%ε~~πᾰτο";
    pluperfect_pass_1: "ἐ%ε~~μην", _, _;
    pluperfect_pass_2: _, _, "ἐ%ε~~φθε";
    pluperfect_pass_3: _, "ἐ%ε~~φθην", _;
    future_perfect_ind_act_1: derived, _, derived;
    future_perfect_ind_act_2: derived, derived, derived;
    future_perfect_ind_act_3: derived, _, derived;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_act_1: derived, _, derived;
    future_perfect_opt_act_2: derived, derived, derived;
    future_perfect_opt_act_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_perf: _, _, derived;
    infinitive_futp: derived, _, derived;
    participle_futp: derived, _, derived;
    ),
    // Θωᾰω: 16 words (πεπτω, τᾰττω, ἀλεγω, ϝερρω, φᾱρω, θωαδδω). Like Ῥωομαι, except in 95 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("θωᾰω", 16, "~ω", like Ῥωομαι;
    stem imperfect: "~- like ἐχω";
    ind_act_1: "~ω", _, "~ομεν";
    ind_act_2: "~εις", "~ετον", _;
    ind_act_3: "~ει", _, "~ουσῐ|~ουσῐν";
    ind_mid_2: "~εαι", _, _;
    subj_act_1: _, _, "~ωμεν";
    subj_act_2: "~ῃς", _, _;
    subj_act_3: "~ῃ", "~ητον", "~ωσῐ|~ωσῐν";
    subj_mid_2: "~ηαι", _, _;
    subj_pass_2: "~ηαι", _, _;
    opt_act_1: "~οιμῐ", _, "~οιμεν";
    opt_act_2: "~οις", "~οιτον", _;
    opt_act_3: "~οι", "~οιτην", _;
    present_imperative_act_2: "~ε", _, "~ετε";
    present_imperative_act_3: _, _, "~οντων";
    present_imperative_mid_2: "~εο", _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_mid_1: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: derived, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_pres: "~ειν", _, _;
    infinitive_perf: _, derived, _;
    participle_pres: "~ων", _, _;
    participle_aor: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Σημαινω: 16 words (σημαινω, βαινω, φαινω, ῥαινω, κᾰτᾰβαινω, ὁρμαινω). Like Ληγω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("σημαινω", 16, "~αινω", like Ληγω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem imperfect: "~αιν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰν- like φαινω";
    stem pass_: "~ανθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ην- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ανθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ην- like ἐχω";
    stem pass: "~ανθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~αγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰ- like φαινω";
    stem perfect_ind_mid_2_sg: "~ᾰν- like φαινω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Ἡγεομαι: 15 words (ὀρχεομαι, ἀρνεομαι, ἱκνεομαι, νεομαι, αἰδεομαι, ἀλεομαι). Like Ποιεω, except in 105 cells: ind_act_3 pl, ind_pass_2 sg, subj_act_3 pl, opt_act_1 sg, opt_act_1 pl, opt_act_2 sg, ….
    conjugation!("ἡγεομαι", 15, "~εομαι", like Ποιεω;
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ἑπομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~η- like ἐχω";
    ind_act_3: _, _, "~ουσῐ";
    ind_pass_2: "~ει", _, _;
    subj_act_3: _, _, "~ωσῐ";
    opt_act_1: "~οιην", _, "~οιμεν";
    opt_act_2: "~οιης", "~οιτον", derived;
    opt_act_3: "~οιη", "~οιτην", derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, derived, derived;
    aorist_opt_act_3: derived, derived, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_act_2: derived, derived, _;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    infinitive_futp: _, _, derived;
    participle_aor: derived, _, _;
    participle_futp: _, _, derived;
    ),
    // Πρεσβευω: 15 words (παυω, δρᾱω, ξῡω, προφητευω, ἰαυω, κλειω). Like Βουλευω, except in 19 cells: perfect_ind_pass_1 sg, perfect_ind_pass_3 sg, perfect_ind_pass_3 pl, perfect_subj_mid_3 du, perfect_subj_pass_1 pl, perfect_subj_pass_2 sg, ….
    conjugation!("πρεσβευω", 15, "~ω", like Βουλευω;
    stem pass_: "~σθησ- like χρημᾰτῐζω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~- like ἐχω";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    ),
    // Σειω: 15 words (ἀκουω, ζεω, σειω, δεικνῠω, κελευω, παιω). Like Πρεσβευω, except in 26 cells: perfect_ind_mid_1 sg, perfect_ind_mid_3 sg, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, perfect_subj_mid_1 pl, perfect_subj_mid_2 sg, ….
    conjugation!("σειω", 15, "~ω", like Πρεσβευω;
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem pluperfect: "~σ- like σειω";
    perfect_ind_mid_1: "%ε~σμαι", _, _;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~σᾰται";
    perfect_ind_pass_1: _, _, "%ε~σμεθᾰ";
    perfect_subj_mid_1: _, _, "%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~σμένος ᾖς", "%ε~σμένω ἦτον", "%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "%ε~σμένος ᾖ", _, "%ε~σμένοι ὦσῐ|%ε~σμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~σμένος ὦ", _, _;
    perfect_subj_pass_3: _, _, "%ε~σμένοι ὦσῐ";
    perfect_opt_mid_1: "%ε~σμένος εἴην", _, "%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~σμένος εἴης", "%ε~σμένω εἴητον", "%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "%ε~σμένος εἴη", "%ε~σμένω εἰήτην", "%ε~σμένοι εἴησᾰν";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    participle_perf: _, _, "%ε~σμενος";
    ),
    // Μηκᾰομαι: 14 words (μναομαι, καυχᾰομαι, ἀραομαι, χρᾰομαι, μᾰσαομαι, καταχρᾰομαι). Like Ἡγεομαι, except in 93 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μηκᾰομαι", 14, "~αομαι", like Ἡγεομαι;
    stem pass_: "~ησ- like ποιεω";
    ind_act_1: "~αομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: "~ωμαι", _, "~ωμεθᾰ";
    ind_mid_2: "~ᾳ", "~ᾱσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: derived, derived, "~ᾱσθε";
    ind_pass_3: "~ᾱται", derived, "~ωνται";
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_2: "~ᾳ", "~ᾱσθον", _;
    subj_pass_2: "~ᾳ", _, "~ᾱσθε";
    subj_pass_3: "~ᾱται", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: "~ῳμην", _, "~ῳμεθᾰ";
    opt_mid_2: "~ῳο", _, "~ῳσθε";
    opt_mid_3: "~ῳτο", "~ῳσθην", "~ῳντο";
    opt_pass_2: _, "~ῳσθον", _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: "~ω", derived, "~ᾱσθε";
    present_imperative_mid_3: _, _, "~ᾱσθων";
    present_imperative_pass_2: _, derived, "~ᾱσθε";
    present_imperative_pass_3: "~ᾱσθω", "~ᾱσθων", "~ᾱσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: "ἐ~ωμην", _, "ἐ~ωμεθᾰ";
    imperfect_mid_2: "ἐ~ω", "ἐ~ᾱσθον", _;
    imperfect_mid_3: "ἐ~ᾱτο", _, "ἐ~ωντο";
    imperfect_pass_2: _, derived, "ἐ~ᾱσθε";
    imperfect_pass_3: _, "ἐ~ᾱσθην", _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    infinitive_pres: derived, _, "~ᾱσθαι";
    infinitive_perf: derived, _, _;
    participle_pres: derived, _, "~ωμενος";
    ),
    // Πορσῡνω: 14 words (πληθῡνω, ἀμῡνω, ἰθῡνω, αἰσχῡνω, πλῡνω, μολῡνω). Like Ληγω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πορσῡνω", 14, "~ῡνω", like Ληγω;
    stem lemma: "~ῡν- like βουλευω";
    stem imperfect: "~ῡν- like βουλευω";
    stem future_ind_act_1_sg: "~ῠν- like χρημᾰτῐζω";
    stem pass_: "~ῠνθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῡν- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῡνθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡν- like ἐχω";
    stem pass: "~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῠγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠ- like φαινω";
    stem perfect_ind_mid_2_sg: "~ῠν- like φαινω";
    stem pluperfect_act: "~ῠγκειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_mid_1: _, _, "ἐ%ε~ῠσμεθᾰ";
    pluperfect_mid_2: "ἐ%ε~ῠνσο", "ἐ%ε~ῠνθον", _;
    pluperfect_mid_3: "ἐ%ε~ῠντο", _, "ἐ%ε~ῠνᾰτο";
    pluperfect_pass_1: "ἐ%ε~ῠσμην", _, _;
    pluperfect_pass_2: _, _, "ἐ%ε~ῠνθε";
    pluperfect_pass_3: _, "ἐ%ε~ῠνθην", _;
    infinitive_perf: _, _, derived;
    ),
    // Εὐλογεω: 13 words (εὐδοκεω, ὀλιγαρχεω, μοναρχεω, χραισμεω, οἰκοφθορεω, ὁμᾰδεω). Like Σκοπεω, except in 49 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("εὐλογεω", 13, "~εω", like Σκοπεω;
    stem imperfect: "~- like εὐλογεω";
    stem aorist_ind_act_1_sg: "~ησ- like εὐλογεω";
    stem perfect_ind_act_1_sg: "~ηκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~ησ- like ἐλπω";
    stem pluperfect: "~η- like ἀνῐστημῐ";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_2: derived, _, _;
    aorist_ind_pass_2: _, "~ηθητον", _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_1: "~ημαι", _, _;
    perfect_ind_mid_3: "~ηται", derived, "~ηνται";
    perfect_ind_pass_1: _, _, "~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_1: _, _, "~ημένοι ὦμεν";
    perfect_subj_mid_2: "~ημένος ᾖς", "~ημένω ἦτον", "~ημένοι ἦτε";
    perfect_subj_mid_3: "~ημένος ᾖ", _, "~ημένοι ὦσῐ|~ημένοι ὦσῐν";
    perfect_subj_pass_1: "~ημένος ὦ", _, _;
    perfect_subj_pass_3: _, _, "~ημένοι ὦσῐ";
    perfect_opt_act_1: derived, _, _;
    perfect_opt_mid_1: "~ημένος εἴην", _, "~ημένοι εἴημεν";
    perfect_opt_mid_2: "~ημένος εἴης", "~ημένω εἴητον", "~ημένοι εἴητε";
    perfect_opt_mid_3: "~ημένος εἴη", "~ημένω εἰήτην", "~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ηκειν", _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "~ημενος";
    ),
    // Αἰθω: 13 words (πειθω, αἰθω, περθω, ληθω, κλωθω, κευθω). Like Σειω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("αἰθω", 13, "~θω", like Σειω;
    stem lemma: "~θ- like ἐχω";
    stem imperfect: "~θ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_3: _, _, "%ε~θᾰται";
    perfect_subj_act_3: _, derived, derived;
    perfect_subj_mid_3: _, _, "%ε~σμένοι ὦσῐ";
    perfect_subj_pass_3: _, _, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_perf: derived, _, _;
    ),
    // Σκᾰνδᾰλῐζω: 12 words (σκᾰνδᾰλῐζω, δειγμᾰτῐζω, βλυζω, βᾰστᾰζω, λεσβιαζω, σιφνιαζω). Like Βουλευω with `ˇ` after each pattern, except in 47 cells: perfect_ind_act_1 pl, perfect_ind_act_2 sg, perfect_ind_act_2 du, perfect_ind_act_2 pl, perfect_ind_act_3 sg, perfect_ind_act_3 du, ….
    conjugation!("σκᾰνδᾰλῐζω", 12, "~ωˇ", like Βουλευω with "ˇ";
    perfect_ind_act_1: _, _, "%ε~κᾰμενˇ";
    perfect_ind_act_2: "%ε~κᾰςˇ", "%ε~κᾰτονˇ", "%ε~κᾰτεˇ";
    perfect_ind_act_3: "%ε~κεˇ", derived, "%ε~κᾱσῐˇ";
    perfect_ind_mid_1: _, _, "%ε~μεθᾰˇ";
    perfect_ind_mid_2: _, _, "%ε~σθεˇ";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_act_1: "%ε~κωˇ", _, "%ε~κωμενˇ";
    perfect_subj_act_2: "%ε~κῃςˇ", "%ε~κητονˇ", "%ε~κητεˇ";
    perfect_subj_act_3: "%ε~κῃˇ", derived, "%ε~κωσῐˇ";
    perfect_subj_mid_1: "%ε~μένος ὦˇ", _, _;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: "%ε~κοιμῐˇ", _, _;
    perfect_imperative_act_2: derived, _, _;
    perfect_imperative_mid_2: _, _, derived;
    perfect_imperative_mid_3: "%ε~σθωˇ", "%ε~σθωνˇ", derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_act_1: _, _, "ἐ%ε~κεμενˇ";
    pluperfect_act_2: "ἐ%ε~κειςˇ", "ἐ%ε~κετονˇ", "ἐ%ε~κετεˇ";
    pluperfect_act_3: "ἐ%ε~κειˇ", "ἐ%ε~κετηνˇ", "ἐ%ε~κεσᾰνˇ";
    pluperfect_mid_1: "ἐ%ε~μηνˇ", _, _;
    pluperfect_mid_2: _, _, "ἐ%ε~σθεˇ";
    pluperfect_mid_3: _, "ἐ%ε~σθηνˇ", _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    participle_perf: "%ε~κωςˇ", "%ε~μενοςˇ", derived;
    ),
    // Χᾰλεπτω: 12 words (κρῠπτω, κᾰμπτω, ἁπτω, κῠπτω, θᾰπτω, ἰᾰπτω). Like Ῥωομαι, except in 52 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("χᾰλεπτω", 12, "~πτω", like Ῥωομαι;
    stem lemma: "~πτ- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ψ- like ἐχω";
    stem pass_: "~φθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~φ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~- like ἁπτω";
    stem pluperfect_act: "~φειν- like ποιεω";
    stem pluperfect: "~- like ἁπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: "ἐ~πτον", _, _;
    imperfect_act_2: "ἐ~πτες", _, "ἐ~πτετε";
    imperfect_act_3: "ἐ~πτε", _, _;
    imperfect_mid_1: "ἐ~πτομην", _, "ἐ~πτομεθᾰ";
    imperfect_mid_2: "ἐ~πτου", "ἐ~πτεσθον", _;
    imperfect_mid_3: "ἐ~πτετο", _, "ἐ~πτοντο";
    imperfect_pass_2: _, derived, "ἐ~πτεσθε";
    imperfect_pass_3: _, "ἐ~πτεσθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Λογῐζομαι: 12 words (λογῐζομαι, χᾰρῐζομαι, ἁζομαι, λῐᾰζομαι, πλειστηρῐζομαι, ληϊζομαι). Like Χρημᾰτῐζω, except in 48 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λογῐζομαι", 12, "~ζομαι", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~- like φαινω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, _, "%ε~σμένοι ὦσῐ";
    perfect_opt_act_1: derived, _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    ),
    // Σῑνομαι: 12 words (ἑζομαι, πετομαι, βουλομαι, οἰομαι, οἰχομαι, ἐρομαι). Like Θωᾰω, except in 55 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_3 du, ….
    conjugation!("σῑνομαι", 12, "~ομαι", like Θωᾰω;
    stem lemma: "~- like βουλομαι";
    stem imperfect: "~- like βουλομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~- like ἐχω";
    stem aorist_subj_act_1_sg: "~- like ἐχω";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Στεινω: 12 words (κειρω, τεινω, πειρω, θεινω, ἀειρω, ἐγειρω). Like Πεμπω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("στεινω", 12, "~ει~ω", like Πεμπω;
    stem lemma: "~ει~- like βᾰπτῐζω";
    stem imperfect: "~ει~- like ἐχω";
    stem future_ind_act_1_sg: "~ε~- like φαινω";
    stem pass_: "~ᾰ~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ει~- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ει~- like ἐχω";
    stem pass: "~ᾰ~- like ἀειρω";
    stem perfect_ind_act_1_sg: "~ᾰ~κ- like στηρῐζω";
    stem pluperfect: "~ᾰ~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἐ~ᾰ~μαι", _, _;
    perfect_ind_mid_2: "ἐ~ᾰ~σαι", "ἐ~ᾰ~θον", _;
    perfect_ind_mid_3: "ἐ~ᾰ~ται", _, "ἐ~ᾰ~ᾰται";
    perfect_ind_pass_1: _, _, "ἐ~ᾰ~μεθᾰ";
    perfect_ind_pass_2: _, _, "ἐ~ᾰ~θε";
    perfect_subj_mid_1: _, _, "ἐ~ᾰ~μένοι ὦμεν";
    perfect_subj_mid_2: "ἐ~ᾰ~μένος ᾖς", "ἐ~ᾰ~μένω ἦτον", "ἐ~ᾰ~μένοι ἦτε";
    perfect_subj_mid_3: "ἐ~ᾰ~μένος ᾖ", _, "ἐ~ᾰ~μένοι ὦσῐ";
    perfect_subj_pass_1: "ἐ~ᾰ~μένος ὦ", _, _;
    perfect_opt_mid_1: "ἐ~ᾰ~μένος εἴην", _, "ἐ~ᾰ~μένοι εἴημεν";
    perfect_opt_mid_2: "ἐ~ᾰ~μένος εἴης", "ἐ~ᾰ~μένω εἴητον", "ἐ~ᾰ~μένοι εἴητε";
    perfect_opt_mid_3: "ἐ~ᾰ~μένος εἴη", "ἐ~ᾰ~μένω εἰήτην", "ἐ~ᾰ~μένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐ~ᾰ~σο", _, "ἐ~ᾰ~θε";
    perfect_imperative_mid_3: _, _, "ἐ~ᾰ~θων";
    perfect_imperative_pass_2: _, _, "ἐ~ᾰ~θε";
    perfect_imperative_pass_3: "ἐ~ᾰ~θω", "ἐ~ᾰ~θων", "ἐ~ᾰ~θων";
    pluperfect_act_1: "ἐ~ᾰ~κειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ἐ~ᾰ~θαι", _;
    participle_perf: _, _, "ἐ~ᾰ~μενος";
    ),
    // Δῐωκω: 12 words (βρῡκω, πεκω, πλεκω, τηκω, ἱληκω, δῐωκω). Like Τᾰσσω, except in 40 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("δῐωκω", 12, "~κω", like Τᾰσσω;
    stem lemma: "~κ- like βᾰπτῐζω";
    stem imperfect: "~κ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_3: _, _, "%ε~χᾰται";
    pluperfect_mid_3: _, _, "ἐ%ε~χᾰτο";
    ),
    // Πῠρσαινω: 11 words (ἐοικᾰ, κειμαι, δυναμαι, οἰδᾰ, δει, ἐτλην). Like Θωᾰω, except in 20 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πῠρσαινω", 11, "~", like Θωᾰω;
    stem lemma: "~- like βᾰπτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Ὁμᾰρτεω: 11 words (πωλεω, αἱρεω, ἀγραυλεω, αἰνεω, βῑνεω, ὑμνεω). Like Μελλω, except in 26 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ὁμᾰρτεω", 11, "~εω", like Μελλω;
    stem lemma: "~ε- like βᾰπτῐζω";
    stem imperfect: "~ε- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    ),
    // Ζωννῡμῐ: 11 words (ῥωννῡμῐ, ἑννῡμῐ, πετᾰννῡμῐ, σβεννῡμῐ, κερᾰννῡμῐ, ζωννῡμῐ). Like Αἰθω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζωννῡμῐ", 11, "~ννῡμῐ", like Αἰθω;
    stem lemma: "~νν- like σβεννῡμῐ";
    stem imperfect: "~νν- like σβεννῡμῐ";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~σ- like σκοπεω";
    stem pluperfect: "~- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Χεω: 11 words (πνεω, ῥεω, θεω, πλεω, χεω, δῐαρρεω). Like Πῠρσαινω, except in 60 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_3 du, ind_pass_2 du, ind_pass_2 pl, ….
    conjugation!("χεω", 11, "~ω", like Πῠρσαινω;
    stem future_ind_act_1_sg: "~υσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~υσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~υσ- like χεω";
    stem pass: "~υσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~υκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~υσ- like χεω";
    stem perfect_ind_mid_2_sg: "~υσ- like βουλευω";
    ind_act_2: "~ις", "~ιτον", _;
    ind_act_3: "~ι", _, _;
    ind_mid_3: _, "~ισθον", _;
    ind_pass_2: _, "~ισθον", "~ισθε";
    ind_pass_3: "~ιται", "~ισθον", _;
    present_imperative_act_2: "~ι", _, "~ιτε";
    present_imperative_mid_2: _, "~ισθον", "~ισθε";
    present_imperative_pass_2: _, "~ισθον", "~ισθε";
    present_imperative_pass_3: "~ισθω", "~ισθων", _;
    imperfect_act_2: "ἐ~ις", _, "ἐ~ιτε";
    imperfect_act_3: "ἐ~ι", _, _;
    imperfect_mid_3: "ἐ~ιτο", _, _;
    imperfect_pass_2: _, "ἐ~ισθον", "ἐ~ισθε";
    imperfect_pass_3: _, "ἐ~ισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_act_1: "ἐ~υσᾰ", _, "ἐ~υσᾰμεν";
    aorist_ind_act_2: _, _, "ἐ~υσᾰτε";
    aorist_ind_act_3: "ἐ~υσε", _, "ἐ~υσᾰν";
    aorist_subj_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: "~ιν", _, "~ισθαι";
    infinitive_perf: _, _, derived;
    ),
    // Ζευγνῡμῐ: 10 words (ῥηγνῡμῐ, πηγνῡμῐ, μῑγνῡμῐ, ζευγνῡμῐ, οἰγνῡμῐ, ὀμοργνῡμῐ). Like Τᾰσσω, except in 39 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζευγνῡμῐ", 10, "~γνῡμῐ", like Τᾰσσω;
    stem lemma: "~γν- like σβεννῡμῐ";
    stem imperfect: "~γν- like σβεννῡμῐ";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    ),
    // Σοφῐζω: 10 words (σοφῐζω, ἑλληνῐζω, σῳζω, ἀγορᾰζω, ἁγνῐζω, κεᾰζω). Like Χρημᾰτῐζω, except in 6 cells: perfect_ind_mid_3 pl, pluperfect_pass_1 pl, pluperfect_pass_2 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("σοφῐζω", 10, "~ζω", like Χρημᾰτῐζω;
    stem pluperfect: "~σ- like σειω";
    perfect_ind_mid_3: _, _, "%ε~σᾰται";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Σπευδω: 10 words (ᾀδω, ἀειδω, μεδω, δῐδω, σπευδω, ψευδω). Like Ζωννῡμῐ, except in 51 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("σπευδω", 10, "~δω", like Ζωννῡμῐ;
    stem lemma: "~δ- like βᾰπτῐζω";
    stem imperfect: "~δ- like ἐχω";
    stem pluperfect: "~- like πειρᾰζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_1: "ἐ~σμαι", _, _;
    perfect_ind_mid_3: "ἐ~σται", _, "ἐ~δᾰται";
    perfect_ind_pass_1: _, _, "ἐ~σμεθᾰ";
    perfect_subj_mid_1: _, _, "ἐ~σμένοι ὦμεν";
    perfect_subj_mid_2: "ἐ~σμένος ᾖς", "ἐ~σμένω ἦτον", "ἐ~σμένοι ἦτε";
    perfect_subj_mid_3: "ἐ~σμένος ᾖ", _, "ἐ~σμένοι ὦσῐ";
    perfect_subj_pass_1: "ἐ~σμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐ~σμένος εἴην", _, "ἐ~σμένοι εἴημεν";
    perfect_opt_mid_2: "ἐ~σμένος εἴης", "ἐ~σμένω εἴητον", "ἐ~σμένοι εἴητε";
    perfect_opt_mid_3: "ἐ~σμένος εἴη", "ἐ~σμένω εἰήτην", "ἐ~σμένοι εἴησᾰν";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    participle_perf: _, _, "ἐ~σμενος";
    ),
    // Βᾰδιζω: 10 words (εὐαγγελιζω, βᾰδιζω, στρᾰβιζω, καθιζω, στιγματιζω, βαλλιζω). Like Πεμπω, except in 88 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("βᾰδιζω", 10, "~~ζω", like Πεμπω;
    stem lemma: "~~ζ- like βουλευω";
    stem imperfect: "~~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~~- like χρημᾰτῐζω";
    stem pass_: "~~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~σθητον- like ποιεω";
    stem pass: "~~σθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~σ- like χεω";
    stem pluperfect_act: "~~κειν- like ποιεω";
    stem pluperfect: "~~σ- like σειω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~~σω", _, _;
    aorist_subj_act_2: "~~σῃς", "~~σητον", _;
    aorist_subj_act_3: "~~σῃ", _, "~~σωσῐ|~~σωσῐν";
    aorist_subj_mid_1: _, _, "~~σωμεθᾰ";
    aorist_subj_mid_2: _, "~~σησθον", _;
    aorist_opt_act_1: "~~σαιμῐ", _, "~~σαιμεν";
    aorist_opt_act_2: "~~σειᾰς|~~σαις", "~~σαιτον", "~~σαιτε";
    aorist_opt_act_3: "~~σειε|~~σειεν|~~σαι", "~~σαιτην", "~~σειᾰν|~~σαιεν";
    aorist_opt_mid_1: "~~σαιμην", _, _;
    aorist_imperative_act_2: "~~σον", "~~σᾰτον", _;
    aorist_imperative_act_3: _, _, "~~σᾰντων";
    aorist_imperative_mid_2: "~~σαι", "~~σᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~~σᾰσθων";
    perfect_ind_mid_2: "%ε~~σαι", "%ε~~σθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~~σθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~~σο", _, "%ε~~σθε";
    perfect_imperative_mid_3: _, _, "%ε~~σθων";
    perfect_imperative_pass_2: _, _, "%ε~~σθε";
    perfect_imperative_pass_3: "%ε~~σθω", "%ε~~σθων", "%ε~~σθων";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑσα~", _, _;
    infinitive_perf: _, "%ε~ῑσθα~", _;
    participle_aor: "~~σᾱς", "~~σᾰμενος", _;
    ),
    // Χραω: 9 words (γλᾰγᾰω, χραω, σκῐαω, τρῠγᾰω, πασχητῐαω, κνᾰω). Like Νῑκαω, except in 14 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_pass_3 pl, aorist_opt_pass_1 pl, aorist_opt_pass_2 du, ….
    conjugation!("χραω", 9, "~αω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem pass_: "~ησθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ησθητον- like ποιεω";
    stem pass: "~ησθ- like ἐχω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Νιστημῐ: 9 words (ἱστημῐ, ἱημῐ, δαμνημῐ, φημῐ, ξῠνιστημῐ, ὀνινημῐ). Like Πῠρσαινω, except in 102 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("νιστημῐ", 9, "~ημῐ", like Πῠρσαινω;
    stem imperfect: "~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem pass_: "~ᾰθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ἱημῐ";
    stem pass: "~ᾰθ- like ἀειρω";
    stem perfect_ind_mid_2_sg: "~ηξ- like ἱημῐ";
    ind_act_1: "~ημῐ", _, "~ᾰμεν";
    ind_act_2: "~ης", "~ᾰτον", _;
    ind_act_3: "~ησῐ", _, "~ᾱσῐ";
    ind_mid_1: "~ᾰμαι", _, "~ᾰμεθᾰ";
    ind_mid_2: "~ᾰσαι", _, _;
    ind_mid_3: _, "~ᾰσθον", _;
    ind_pass_2: _, "~ᾰσθον", "~ᾰσθε";
    ind_pass_3: "~ᾰται", "~ᾰσθον", "~ᾰνται";
    subj_act_1: "~ω", _, _;
    subj_act_3: _, _, "~ωσῐ|~ωσῐν";
    opt_act_1: "~αιην", _, "~αιμεν|~αιημεν";
    opt_act_2: "~αιης", "~αιτον|~αιητον", "~αιτε|~αιητε";
    opt_act_3: "~αιη", "~αιτην|~αιητην", "~αιεν|~αιησᾰν";
    opt_mid_1: "~αιμην", _, "~αιμεθᾰ";
    opt_mid_2: "~αιο", _, "~αισθε";
    opt_mid_3: "~αιτο", "~αισθην", "~αιντο";
    opt_pass_2: _, "~αισθον", _;
    present_imperative_act_2: "~η", _, "~ᾰτε";
    present_imperative_act_3: _, _, "~ᾰντων";
    present_imperative_mid_2: "~ᾰσο", "~ᾰσθον", "~ᾰσθε";
    present_imperative_mid_3: _, _, "~ᾰσθων";
    present_imperative_pass_2: _, "~ᾰσθον", "~ᾰσθε";
    present_imperative_pass_3: "~ᾰσθω", "~ᾰσθων", "~ᾰσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_act_1: "ἐ~ην", _, "ἐ~ημεν";
    aorist_ind_act_2: _, _, "ἐ~ητε";
    aorist_ind_act_3: "ἐ~η", _, "ἐ~ησᾰν";
    aorist_ind_mid_1: "ἐ~ᾰμην", _, _;
    aorist_ind_mid_2: "ἐ~ω", "ἐ~ᾰσθον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, "ἐ~ᾰτον", _;
    perfect_subj_act_3: _, "ἐ~ητον", _;
    perfect_opt_act_1: _, _, "ἐ~αιμεν";
    perfect_opt_act_2: "ἐ~αιης", "ἐ~αιτον", "ἐ~αιτε";
    perfect_opt_act_3: "ἐ~αιη", "ἐ~αιτην", "ἐ~αιεν";
    perfect_imperative_act_2: "ἐ~ᾰθῐ", "ἐ~ᾰτον", "ἐ~ᾰτε";
    perfect_imperative_act_3: "ἐ~ᾰτω", "ἐ~ᾰτων", "ἐ~ᾰντων";
    pluperfect_act_1: "ἐι~ηκειν", _, _;
    future_perfect_ind_act_1: "ἐ~ηξω", _, "ἐ~ηξομεν";
    future_perfect_ind_act_2: "ἐ~ηξεις", "ἐ~ηξετον", "ἐ~ηξετε";
    future_perfect_ind_act_3: "ἐ~ηξει", _, "ἐ~ηξουσῐ";
    future_perfect_ind_pass_1: derived, _, _;
    future_perfect_opt_act_1: "ἐ~ηξοιμῐ", _, "ἐ~ηξοιμεν";
    future_perfect_opt_act_2: "ἐ~ηξοις", "ἐ~ηξοιτον", "ἐ~ηξοιτε";
    future_perfect_opt_act_3: "ἐ~ηξοι", "ἐ~ηξοιτην", "ἐ~ηξοιεν";
    infinitive_pres: "~ᾰναι", _, "~ᾰσθαι";
    infinitive_perf: "ἐ~ᾰναι", _, _;
    infinitive_futp: "ἐ~ηξειν", _, _;
    participle_pres: "~ᾱς", _, "~ᾰμενος";
    participle_futp: "ἐ~ηξων", _, _;
    ),
    // Βδᾰλλω: 9 words (θᾰλλω, πᾰλλω, βδᾰλλω, ψᾰλλω, ἰᾰλλω, δαιδᾰλλω). Like Πεμπω, except in 108 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("βδᾰλλω", 9, "~ᾰ~λω", like Πεμπω;
    stem lemma: "~ᾰ~λ- like βουλευω";
    stem imperfect: "~ᾰ~λ- like βουλευω";
    stem aorist_ind_act_1_sg: "~η~- like ἐχω";
    stem aorist_ind_pass_1_sg: "~α~ητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~α~- like ἀειρω";
    stem perfect_ind_mid_1_sg: "~επα~- like θᾰλλω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    future_opt_mid_1: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_2: "~επα~σαι", "~επα~θον", "~επα~θε";
    perfect_ind_pass_3: _, "~επα~θον", _;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: "~επα~σο", "~επα~θον", "~επα~θε";
    perfect_imperative_pass_3: "~επα~θω", "~επα~θων", "~επα~θων";
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_fut: derived, _, _;
    infinitive_perf: derived, derived, _;
    participle_perf: _, _, derived;
    ),
    // Ἐνᾰντῐοομαι: 8 words (στραγγᾰλοομαι, χειροομαι, ἐνᾰντῐοομαι, δεξῐοομαι, λαχνοομαι, λουτροομαι). Like Ῥωομαι, except in 68 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_mid_3 du, ….
    conjugation!("ἐνᾰντῐοομαι", 8, "~οομαι", like Ῥωομαι;
    stem future_ind_act_1_sg: "~ωσ- like ἑπομαι";
    stem pass_: "~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ωσ- like ἑπομαι";
    stem aorist_ind_pass_1_sg: "~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ωσ- like ἑπομαι";
    stem pass: "~ωθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ω- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ωσ- like βουλευω";
    stem pluperfect: "~ω- like ποιεω";
    ind_act_1: "~οομαι", _, _;
    ind_mid_1: "~ουμαι", _, "~ουμεθᾰ";
    ind_mid_2: "~οι", "~ουσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, "~ουσθε";
    ind_pass_3: "~ουται", derived, "~ουνται";
    subj_mid_2: "~οι", "~ωσθον", _;
    subj_pass_2: "~οι", _, "~ωσθε";
    subj_pass_3: "~ωται", _, _;
    present_imperative_mid_2: _, derived, "~ουσθε";
    present_imperative_mid_3: _, _, "~ουσθων";
    present_imperative_pass_2: _, derived, "~ουσθε";
    present_imperative_pass_3: "~ουσθω", "~ουσθων", "~ουσθων";
    imperfect_mid_1: "ἐ~ουμην", _, "ἐ~ουμεθᾰ";
    imperfect_mid_2: _, "ἐ~ουσθον", _;
    imperfect_mid_3: "ἐ~ουτο", _, "ἐ~ουντο";
    imperfect_pass_2: _, derived, "ἐ~ουσθε";
    imperfect_pass_3: _, "ἐ~ουσθην", _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~ουσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ουμενος";
    ),
    // Πλᾰσσω: 8 words (πλᾰσσω, πᾰσσω, βρᾰσσω, ἱμᾰσσω, ἐρεσσω, βλῐσσω). Like Ῥωομαι, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πλᾰσσω", 8, "~σω", like Ῥωομαι;
    stem lemma: "~σ- like βουλευω";
    stem imperfect: "~σ- like ἐχω";
    stem future_ind_act_1_sg: "~- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like ἐχω";
    stem aorist_subj_act_1_sg: "~- like ποιεω";
    stem perfect_ind_mid_1_sg: "~- like χεω";
    stem perfect_ind_mid_2_sg: "~- like ποιεω";
    stem pluperfect: "~- like σειω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Ναιρεω: 8 words (ἀναιρεω, ἀφαιρεω, κᾰθαιρεω, ἐξαιρεω, δῐαιρεω, ὑφαιρεω). Like Ληγω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ναιρεω", 8, "~αιρεω", like Ληγω;
    stem lemma: "~αιρ- like ποιεω";
    stem imperfect: "~ῃρ- like εὐλογεω";
    stem future_ind_act_1_sg: "~αιρησ- like ποιεω";
    stem pass_: "~αιρεθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ειλ- like ἀναιρεω";
    stem aorist_subj_act_1_sg: "~ελ- like ἀναιρεω";
    stem pass: "~αιρεθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῃρηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ῃρη- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ῃρησ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~ῃρεθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Προσκᾰλεω: 8 words (ἐπῐκᾰλεω, προσκᾰλεω, σῠγκᾰλεω, προκᾰλεω, δῐασκοπεω, ἐγκᾰλεω).
    conjugation!("προσκᾰλεω", 8, "~~ᾰ~εω";
    stem lemma: "~~ᾰ~- like ἐπῐκᾰλεω";
    stem imperfect: "~ε~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~~ᾰ~εσ- like ἐχω";
    stem pass_: "~~~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~ᾰ~εσ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~ᾰ~εσ- like ἐχω";
    stem pass: "~~~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~εκ~ηκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~~εκ~η- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~~εκ~ησ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~ε~~ηθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Δᾰπτω: 8 words (κοπτω, τῠπτω, βλᾰπτω, ῥᾰπτω, δᾰπτω, σκωπτω). Like Χᾰλεπτω, except in 90 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("δᾰπτω", 8, "~πτω", like Χᾰλεπτω;
    stem lemma: "~πτ- like βουλευω";
    stem imperfect: "~πτ- like βουλευω";
    stem future_ind_act_1_sg: "~ψ- like ποιεω";
    stem pass_: "~πησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ψ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~πητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ποιεω";
    stem pass: "~π- like ἀειρω";
    stem perfect_ind_act_1_sg: "~φ- like ποιεω";
    stem pluperfect_act: "~φ- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~μμαι", _, _;
    perfect_ind_mid_2: "%ε~ψαι", "%ε~φθον", _;
    perfect_ind_mid_3: "%ε~πται", _, "%ε~πᾰται";
    perfect_ind_pass_1: _, _, "%ε~μμεθᾰ";
    perfect_ind_pass_2: _, _, "%ε~φθε";
    perfect_subj_mid_1: _, _, "%ε~μμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~μμένος ᾖς", "%ε~μμένω ἦτον", "%ε~μμένοι ἦτε";
    perfect_subj_mid_3: "%ε~μμένος ᾖ", _, "%ε~μμένοι ὦσῐ|%ε~μμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~μμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~μμένος εἴην", _, "%ε~μμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~μμένος εἴης", "%ε~μμένω εἴητον", "%ε~μμένοι εἴητε";
    perfect_opt_mid_3: "%ε~μμένος εἴη", "%ε~μμένω εἰήτην", "%ε~μμένοι εἴησᾰν";
    perfect_imperative_mid_2: "%ε~ψο", _, "%ε~φθε";
    perfect_imperative_mid_3: _, _, "%ε~φθων";
    perfect_imperative_pass_2: _, _, "%ε~φθε";
    perfect_imperative_pass_3: "%ε~φθω", "%ε~φθων", "%ε~φθων";
    pluperfect_mid_1: _, _, "ἐ%ε~μμεθᾰ";
    pluperfect_mid_2: "ἐ%ε~ψο", "ἐ%ε~φθον", _;
    pluperfect_mid_3: "ἐ%ε~πτο", _, "ἐ%ε~πᾰτο";
    pluperfect_pass_1: "ἐ%ε~μμην", _, _;
    pluperfect_pass_2: _, _, "ἐ%ε~φθε";
    pluperfect_pass_3: _, "ἐ%ε~φθην", _;
    future_perfect_ind_mid_1: "%ε~ψομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~ψεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ψομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ψῃ", "%ε~ψεσθον", "%ε~ψεσθε";
    future_perfect_ind_pass_3: "%ε~ψεται", "%ε~ψεσθον", "%ε~ψονται";
    future_perfect_opt_pass_1: "%ε~ψοιμην", _, "%ε~ψοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~ψοιο", "%ε~ψοισθον", "%ε~ψοισθε";
    future_perfect_opt_pass_3: "%ε~ψοιτο", "%ε~ψοισθην", "%ε~ψοιντο";
    infinitive_perf: _, "%ε~φθαι", _;
    infinitive_futp: _, _, "%ε~ψεσθαι";
    participle_perf: _, _, "%ε~μμενος";
    participle_futp: _, _, "%ε~ψομενος";
    ),
    // Νεμω: 8 words (μενω, ἐδω, νεμω, δερω, δεμω, ξῠμμενω). Like Βᾰδιζω, except in 71 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("νεμω", 8, "~~ω", like Βᾰδιζω;
    stem lemma: "~~- like ἐχω";
    stem imperfect: "~~- like βουλευω";
    stem future_ind_act_1_sg: "~~- like φαινω";
    stem aorist_ind_act_1_sg: "~ι~- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~- like ποιεω";
    stem pass: "~~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~η- like ἐχω";
    stem perfect_ind_mid_2_sg: "~~ησ- like βουλευω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Ψῑλοω: 7 words (στενοω, ἐλευθεροω, πτεροω, κεραυνοω, φορτοω, δολοω). Like Γῡροω, except in 32 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, ….
    conjugation!("ψῑλοω", 7, "~οω", like Γῡροω;
    stem pass_: "~ωθησ- like χρημᾰτῐζω";
    stem perfect_ind_act_1_sg: "~ωκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~ω- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~ωσ- like σκοπεω";
    stem pluperfect_act: "~ωκ- like σκοπεω";
    stem pluperfect: "~ω- like σκοπεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἐπερχομαι: 7 words (προερχομαι, ἐπερχομαι, κᾰτερχομαι, ἀνερχομαι, ξῠνερχομαι, νερχομαι). Like Σῑνομαι, except in 41 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 du, ind_pass_3 du, subj_mid_3 du, ….
    conjugation!("ἐπερχομαι", 7, "~ερχομαι", like Σῑνομαι;
    stem lemma: "~ερχ- like ἐπερχομαι";
    stem imperfect: "~ηρχ- like ἐπερχομαι";
    stem aorist_ind_act_1_sg: "~ηλθ- like ἐπερχομαι";
    stem aorist_subj_act_1_sg: "~ελθ- like ἐπερχομαι";
    stem perfect_ind_act_1_sg: "~εληλῠθ- like ἀναιρεω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_opt_mid_1: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    participle_aor: _, derived, _;
    ),
    // Τελλω: 7 words (βᾰλλω, στελλω, ἀγγελλω, ἀτασθαλλω, τῐλλω, τελλω). Like Νεμω, except in 72 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("τελλω", 7, "~~λω", like Νεμω;
    stem lemma: "~~λ- like βᾰπτῐζω";
    stem imperfect: "~~λ- like ἐχω";
    stem pass_: "~~θησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ι~- like ἐχω";
    stem aorist_subj_act_1_sg: "~ι~- like ἐχω";
    stem perfect_ind_act_1_sg: "~τα~κ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~τα~- like ἐλπω";
    stem pluperfect: "~τα~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_2: "~τα~σαι", "~τα~θον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "~τα~θε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "~τα~σο", _, "~τα~θε";
    perfect_imperative_mid_3: _, _, "~τα~θων";
    perfect_imperative_pass_2: _, _, "~τα~θε";
    perfect_imperative_pass_3: "~τα~θω", "~τα~θων", "~τα~θων";
    pluperfect_act_1: "ἐ~τα~κειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "~τᾱ~θαι", _;
    ),
    // Δῐᾰβαινω: 7 words (ἀλεξω, εἰρω, κλῠω, δῐᾰχεω, σευω, πορφῠρω). Like Πῠρσαινω, except in 42 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("δῐᾰβαινω", 7, "~ω", like Πῠρσαινω;
    stem imperfect: "~- like δῐᾰβαινω";
    stem aorist_ind_act_1_sg: "~- like ἐλπω";
    stem aorist_subj_act_1_sg: "~- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~- like δῐᾰβαινω";
    stem pluperfect: "~- like δῐᾰβαινω";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~κειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Φειδομαι: 7 words (εἰδομαι, ἐλδομαι, μελδομαι, ἡδομαι, μηδομαι, λῐνδομαι). Like Ῥωομαι, except in 66 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 du, ind_pass_3 du, subj_mid_3 du, ….
    conjugation!("φειδομαι", 7, "~δομαι", like Ῥωομαι;
    stem lemma: "~δ- like ἐπερχομαι";
    stem imperfect: "~δ- like ἐπερχομαι";
    stem pass_: "~σθησ- like ποιεω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_2: "~σῃ|~σει", _, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_1: "%ε~σμαι", _, _;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~δᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, "%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~σμένος ᾖς", "%ε~σμένω ἦτον", "%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "%ε~σμένος ᾖ", _, "%ε~σμένοι ὦσῐ";
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: "%ε~σμένος εἴην", _, "%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~σμένος εἴης", "%ε~σμένω εἴητον", "%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "%ε~σμένος εἴη", "%ε~σμένω εἰήτην", "%ε~σμένοι εἴησᾰν";
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Πληττω: 7 words (φῠλᾰττω, κηρῡττω, πληττω, σᾰττω, ἀλλᾰττω, ὀρῠττω). Like Ληγω, except in 30 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πληττω", 7, "~ττω", like Ληγω;
    stem lemma: "~ττ- like βουλευω";
    stem imperfect: "~ττ- like βουλευω";
    stem pass_: "~γησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~γητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~γ- like ἀειρω";
    stem perfect_ind_act_1_sg: "~γ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_subj_mid_3: _, _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    ),
    // Εὐφραινω: 6 words (μιαινω, κερδαινω, μελαινω, εὐφραινω, λευκαινω, μωραινω). Like Σημαινω, except in 25 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("εὐφραινω", 6, "~αινω", like Σημαινω;
    stem lemma: "~αιν- like βουλευω";
    stem future_ind_act_1_sg: "~αν- like φαινω";
    stem pass_: "~ανθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ᾱν- like ἐχω";
    stem aorist_subj_act_1_sg: "~ᾱν- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰγκ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Θρῠπτω: 6 words (βᾰπτω, σκηπτω, θρῠπτω, γνᾰμπτω, μᾰρπτω, δρῠπτω). Like Δᾰπτω, except in 35 cells: perfect_ind_act_3 sg, perfect_ind_act_3 pl, perfect_ind_mid_3 pl, perfect_subj_act_3 pl, perfect_opt_act_1 sg, pluperfect_act_1 sg, ….
    conjugation!("θρῠπτω", 6, "~πτω", like Δᾰπτω;
    stem pass_: "~φησ- like χρημᾰτῐζω";
    stem aorist_ind_pass_1_sg: "~φθητον- like ποιεω";
    stem pass: "~φθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~πτ- like ἐχω";
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, _, "%ε~φᾰται";
    perfect_subj_act_3: _, _, derived;
    perfect_opt_act_1: derived, _, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Πειρᾰω: 6 words (κοπῐᾰω, ἀᾰω, ἐρᾰω, πειρᾰω, μειδῐᾰω, ἑστῐᾰω). Like Χραω, except in 43 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, ….
    conjugation!("πειρᾰω", 6, "~ᾰω", like Χραω;
    stem future_ind_act_1_sg: "~ᾱσ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾱθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ποιεω";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾱκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ᾱσ- like βουλευω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, "ἐ%ε~ᾱμεθᾰ";
    pluperfect_mid_2: "ἐ%ε~ᾱσο", "ἐ%ε~ᾱσθον", _;
    pluperfect_mid_3: "ἐ%ε~ᾱτο", _, "ἐ%ε~ᾱντο";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Δαινῡμῐ: 6 words (δεικνῡμῐ, ὀρνῡμῐ, ὀμνῡμῐ, δαινῡμῐ, στορνῡμῐ, γνῡμῐ). Like Ποικιλλω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δαινῡμῐ", 6, "~νῡμῐ", like Ποικιλλω;
    stem lemma: "~ν- like σβεννῡμῐ";
    stem imperfect: "~ν- like σβεννῡμῐ";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Περαινω: 6 words (κραινω, καινω, ὑγῐαινω, ὑδραινω, περαινω, ῥῠπαινω). Like Εὐφραινω, except in 40 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("περαινω", 6, "~αινω", like Εὐφραινω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ᾰν- like φαινω";
    stem pass_: "~ᾰνθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰνθητον- like ποιεω";
    stem pass: "~ᾰνθ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    infinitive_perf: derived, _, _;
    ),
    // Λῡω: 6 words (λῡω, δῡω, βλῡω, καμμῡω, καταμῡω, κᾰσσῡω). Like Μελλω, except in 85 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λῡω", 6, "~ῡω", like Μελλω;
    stem lemma: "~ῡ- like βουλευω";
    stem imperfect: "~ῡ- like βουλευω";
    stem future_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem pass_: "~ῠθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῠθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡσ- like ποιεω";
    stem pass: "~ῠθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῠ- like ποιεω";
    stem pluperfect_act: "~ῠκειν- like ποιεω";
    stem pluperfect: "~ῠ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: "%ε~ῠσαι", "%ε~ῠσθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~ῠσθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ῠσο", _, "%ε~ῠσθε";
    perfect_imperative_mid_3: _, _, "%ε~ῠσθων";
    perfect_imperative_pass_2: _, _, "%ε~ῠσθε";
    perfect_imperative_pass_3: "%ε~ῠσθω", "%ε~ῠσθων", "%ε~ῠσθων";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~ῡσομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~ῡσεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ῡσομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ῡσῃ", "%ε~ῡσεσθον", "%ε~ῡσεσθε";
    future_perfect_ind_pass_3: "%ε~ῡσεται", "%ε~ῡσεσθον", "%ε~ῡσονται";
    future_perfect_opt_pass_1: "%ε~ῡσοιμην", _, "%ε~ῡσοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~ῡσοιο", "%ε~ῡσοισθον", "%ε~ῡσοισθε";
    future_perfect_opt_pass_3: "%ε~ῡσοιτο", "%ε~ῡσοισθην", "%ε~ῡσοιντο";
    infinitive_perf: _, "%ε~ῠσθαι", _;
    infinitive_futp: _, _, "%ε~ῡσεσθαι";
    participle_futp: _, _, "%ε~ῡσομενος";
    ),
    // Ἀλῠω: 6 words (φῠω, κῠω, κωλῠω, κᾰτᾰδυω, ἀλῠω, μηνῠω). Like Λῡω, except in 121 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀλῠω", 6, "~ῠω", like Λῡω;
    stem imperfect: "~ῠ- like βουλευω";
    stem pass_: "~ῡθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῡθητον- like ποιεω";
    stem pass: "~ῡθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῡκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῡ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ῡσ- like βουλευω";
    stem pluperfect_act: "~ῡκειν- like ποιεω";
    stem pluperfect: "~ῡ- like ποιεω";
    ind_act_1: "~ῠω", _, "~ῠομεν";
    ind_act_2: "~ῠεις", "~ῠετον", _;
    ind_act_3: "~ῠει", _, "~ῠουσῐ|~ῠουσῐν";
    ind_mid_1: "~ῠομαι", _, "~ῠομεθᾰ";
    ind_mid_2: "~ῠῃ|~ῠει", "~ῠεσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, "~ῠεσθε";
    ind_pass_3: "~ῠεται", derived, "~ῠονται";
    subj_act_1: _, _, "~ῠωμεν";
    subj_act_2: "~ῠῃς", _, _;
    subj_act_3: "~ῠῃ", "~ῠητον", "~ῠωσῐ|~ῠωσῐν";
    subj_mid_1: "~ῠωμαι", _, _;
    subj_mid_2: _, "~ῠησθον", _;
    subj_pass_1: _, _, "~ῠωμεθᾰ";
    subj_pass_2: _, _, "~ῠησθε";
    subj_pass_3: "~ῠηται", _, "~ῠωνται";
    opt_act_1: "~ῠοιμῐ", _, "~ῠοιμεν";
    opt_act_2: "~ῠοις", "~ῠοιτον", _;
    opt_act_3: "~ῠοι", "~ῠοιτην", _;
    opt_mid_1: "~ῠοιμην", _, "~ῠοιμεθᾰ";
    opt_mid_2: "~ῠοιο", _, "~ῠοισθε";
    opt_mid_3: "~ῠοιτο", "~ῠοισθην", "~ῠοιντο";
    opt_pass_2: _, "~ῠοισθον", _;
    present_imperative_act_2: "~ῠε", _, "~ῠετε";
    present_imperative_act_3: _, _, "~ῠοντων";
    present_imperative_mid_2: "~ῠου", derived, "~ῠεσθε";
    present_imperative_mid_3: _, _, "~ῠεσθων";
    present_imperative_pass_2: _, derived, "~ῠεσθε";
    present_imperative_pass_3: "~ῠεσθω", "~ῠεσθων", "~ῠεσθων";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_pres: "~ῠειν", _, "~ῠεσθαι";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, derived;
    participle_pres: "~ῠων", _, "~ῠομενος";
    participle_futp: _, _, derived;
    ),
    // Ποιμαινω: 6 words (ἐπῐφαινω, ποιμαινω, χλῑαινω, λῑμαινω, ἀλινω, ξηραινω). Like Βᾰδιζω, except in 113 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ποιμαινω", 6, "~~ινω", like Βᾰδιζω;
    stem lemma: "~~ιν- like βᾰπτῐζω";
    stem imperfect: "~~ιν- like ποιμαινω";
    stem future_ind_act_1_sg: "~~ν- like φαινω";
    stem aorist_ind_act_1_sg: "~~ν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~~νθητον- like ποιεω";
    stem pass: "~~νθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~- like φαινω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_1: "~~νω", _, _;
    aorist_subj_act_2: "~~νῃς", "~~νητον", _;
    aorist_subj_act_3: "~~νῃ", _, derived;
    aorist_subj_mid_1: _, _, "~~νωμεθᾰ";
    aorist_subj_mid_2: _, "~~νησθον", _;
    aorist_opt_act_1: "~~ναιμῐ", _, "~~ναιμεν";
    aorist_opt_act_2: "~~νειᾰς", "~~ναιτον", "~~ναιτε";
    aorist_opt_act_3: "~~νειε", "~~ναιτην", "~~νειᾰν";
    aorist_opt_mid_1: "~~ναιμην", _, _;
    aorist_imperative_act_2: "~~νον", "~~νᾰτον", _;
    aorist_imperative_act_3: _, _, "~~νᾰντων";
    aorist_imperative_mid_2: "~~ναι", "~~νᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~~νᾰσθων";
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "%ε~~νσαι", "%ε~~νθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~~νθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~~νσο", _, "%ε~~νθε";
    perfect_imperative_mid_3: _, _, "%ε~~νθων";
    perfect_imperative_pass_2: _, _, "%ε~~νθε";
    perfect_imperative_pass_3: "%ε~~νθω", "%ε~~νθων", "%ε~~νθων";
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_aor: "~ᾱν~ι", _, _;
    infinitive_perf: derived, "%ε~ᾱνθ~ι", _;
    participle_aor: "~~νᾱς", "~~νᾰμενος", _;
    ),
    // Βῐᾰζομαι: 6 words (στοχᾰζομαι, ἐργᾰζομαι, λᾰζομαι, ἀσπᾰζομαι, βῐᾰζομαι, ἰχθῠᾰζομαι). Like Φειδομαι, except in 43 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, ind_pass_2 du, ind_pass_3 du, ….
    conjugation!("βῐᾰζομαι", 6, "~ζομαι", like Φειδομαι;
    stem lemma: "~ζ- like βουλομαι";
    stem imperfect: "~ζ- like βουλομαι";
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~σ- like βουλευω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, "%ε~σμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_pass_1: "%ε~σμένος ὦ", _, _;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "%ε~σμενος";
    ),
    // Μνημονευω: 5 words (στεφω, μνημονευω, στρᾰτευω, στρᾰτοπεδευω, στῡω). Like Βουλευω, except in 33 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, ….
    conjugation!("μνημονευω", 5, "~ω", like Βουλευω;
    stem pass_: "~θησ- like χρημᾰτῐζω";
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~σ- like σκοπεω";
    stem pluperfect: "~- like σκοπεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἐ~κειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Τελεω: 5 words (ἐμεω, ἀρκεω, τελεω, βδεω, νεικεω). Like Ἡγεομαι, except in 49 cells: ind_act_3 pl, ind_mid_2 sg, ind_pass_2 sg, subj_act_3 pl, opt_act_1 sg, opt_act_1 pl, ….
    conjugation!("τελεω", 5, "~εω", like Ἡγεομαι;
    stem future_ind_act_1_sg: "~- like φαινω";
    stem pass_: "~εσθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~εσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~εσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~εσ- like ποιεω";
    stem pass: "~εσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~εσ- like χεω";
    stem perfect_ind_mid_2_sg: "~εσ- like βουλευω";
    stem pluperfect_act: "~εκειν- like ποιεω";
    stem pluperfect: "~εσ- like σειω";
    ind_act_3: _, _, "~ουσῐ|~ουσῐν";
    ind_mid_2: "~ει", _, _;
    ind_pass_2: derived, _, _;
    subj_act_3: _, _, "~ωσῐ|~ωσῐν";
    opt_act_1: "~οιην|~οιμῐ", _, "~οιμεν|~οιημεν";
    opt_act_2: "~οιης|~οις", "~οιτον|~οιητον", "~οιτε|~οιητε";
    opt_act_3: "~οιη|~οι", "~οιτην|~οιητην", "~οιεν|~οιησᾰν";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Μᾰρτῠρεω: 5 words (μᾰρτῠρεω, λοιδορεω, μᾰραυγεω, δονεω, κερτομεω). Like Ποιεω, except in 20 cells: aorist_ind_pass_2 du, future_perfect_ind_mid_1 sg, future_perfect_ind_mid_3 du, future_perfect_ind_pass_1 pl, future_perfect_ind_pass_2 sg, future_perfect_ind_pass_2 du, ….
    conjugation!("μᾰρτῠρεω", 5, "~εω", like Ποιεω;
    stem pass_: "~ηθησ- like χρημᾰτῐζω";
    stem pass: "~ηθ- like μᾰρτῠρεω";
    aorist_ind_pass_2: _, "~ηθητον", _;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Μαχομαι: 5 words (μαχομαι, πῠνθανομαι, εχθανομαι, τασσομαι, παζομαι). Like Ποιμαινω, except in 138 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μαχομαι", 5, "~α~ομαι", like Ποιμαινω;
    stem imperfect: "~ᾰ~- like βουλομαι";
    stem future_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~εμᾰ~η- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~εμᾰ~ησ- like ἐλπω";
    ind_act_1: "~α~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: "~ᾰ~ομαι", _, "~ᾰ~ομεθᾰ";
    ind_mid_2: "~ᾰ~ῃ", "~ᾰ~εσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, "~ᾰ~εσθε";
    ind_pass_3: "~ᾰ~εται", derived, "~ᾰ~ονται";
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ᾰ~ωμαι", _, _;
    subj_mid_2: "~ᾰ~ῃ", "~ᾰ~ησθον", _;
    subj_pass_1: _, _, "~ᾰ~ωμεθᾰ";
    subj_pass_2: "~ᾰ~ῃ", _, "~ᾰ~ησθε";
    subj_pass_3: "~ᾰ~ηται", _, "~ᾰ~ωνται";
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: "~ᾰ~οιμην", _, "~ᾰ~οιμεθᾰ";
    opt_mid_2: "~ᾰ~οιο", _, "~ᾰ~οισθε";
    opt_mid_3: "~ᾰ~οιτο", "~ᾰ~οισθην", "~ᾰ~οιντο";
    opt_pass_2: _, "~ᾰ~οισθον", _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: "~ᾰ~ου", derived, "~ᾰ~εσθε";
    present_imperative_mid_3: _, _, "~ᾰ~εσθων";
    present_imperative_pass_2: _, derived, "~ᾰ~εσθε";
    present_imperative_pass_3: "~ᾰ~εσθω", "~ᾰ~εσθων", "~ᾰ~εσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, derived, derived;
    aorist_opt_act_3: derived, derived, derived;
    aorist_imperative_act_2: derived, derived, _;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: derived, _, "~ᾰ~εσθαι";
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    infinitive_perf: _, _, derived;
    participle_pres: derived, _, "~ᾰ~ομενος";
    participle_aor: derived, _, _;
    ),
    // Λᾰγοθηρεω: 5 words (νεκραγωγεω, φωνομᾰχεω, λᾰγοθηρεω, λᾰβρηγορεω, λᾰρκοφορεω). Like Μαχομαι, except in 65 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, ….
    conjugation!("λᾰγοθηρεω", 5, "~ᾰ~εω", like Μαχομαι;
    stem lemma: "~ᾰ~- like ποιεω";
    stem imperfect: "~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ηθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass: "~ᾰ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ελα~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ελα~η- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ελα~ησ- like ἐλπω";
    stem pluperfect_act: "~ελα~ηκ- like σκοπεω";
    stem pluperfect: "~ελα~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Σειμι: 5 words (ἐξειμι, ἀπειμι, κᾰτειμῐ, προειμι, σειμι). Like Πῠρσαινω, except in 72 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("σειμι", 5, "~ειμι", like Πῠρσαινω;
    ind_act_1: "~ειμι", _, "~ῐμεν";
    ind_act_2: "~ει", "~ῐτον", _;
    ind_act_3: "~εισῐ|~εισῐν", _, "~ῐᾱσῐ|~ῐᾱσῐν";
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: "~ῐω", _, "~ῐωμεν";
    subj_act_2: "~ῐῃς", "~ῐητον", _;
    subj_act_3: "~ῐῃ", derived, "~ῐωσῐ|~ῐωσῐν";
    subj_mid_1: derived, _, _;
    subj_mid_2: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: _, _, derived;
    subj_pass_3: derived, _, derived;
    opt_act_1: "~ῐοιμῐ", _, "~ῐοιμεν";
    opt_act_2: "~ῐοις", "~ῐοιτον", _;
    opt_act_3: "~ῐοι", "~ῐοιτην", _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_act_2: "~ῐθῐ", _, "~ῐτε";
    present_imperative_act_3: _, _, "~ῐοντων";
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: "~ῃᾰ|~ῃειν", _, "~ῃμεν";
    imperfect_act_2: "~ῃεισθᾰ|~ῃεις", _, "~ῃτε";
    imperfect_act_3: "~ῃειν|~ῃει", _, "~ῃσᾰν|~ῃεσᾰν";
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    infinitive_pres: "~ῐεναι", _, derived;
    participle_pres: "~ῐων", _, derived;
    ),
    // Κορινθιαζομαι: 5 words (ἀγωνιζομαι, κορινθιαζομαι, νισσομαι, αἰνισσομαι, μιμνησκομαι). Like Μαχομαι, except in 88 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("κορινθιαζομαι", 5, "~ι~ομαι", like Μαχομαι;
    ind_act_1: "~ι~ομαι", _, _;
    ind_mid_1: "~ῐ~ομαι", _, "~ῐ~ομεθᾰ";
    ind_mid_2: "~ῐ~ῃ", "~ῐ~εσθον", _;
    ind_pass_2: _, _, "~ῐ~εσθε";
    ind_pass_3: "~ῐ~εται", _, "~ῐ~ονται";
    subj_mid_1: "~ῐ~ωμαι", _, _;
    subj_mid_2: "~ῐ~ῃ", "~ῐ~ησθον", _;
    subj_pass_1: _, _, "~ῐ~ωμεθᾰ";
    subj_pass_2: "~ῐ~ῃ", _, "~ῐ~ησθε";
    subj_pass_3: "~ῐ~ηται", _, "~ῐ~ωνται";
    opt_mid_1: "~ῐ~οιμην", _, "~ῐ~οιμεθᾰ";
    opt_mid_2: "~ῐ~οιο", _, "~ῐ~οισθε";
    opt_mid_3: "~ῐ~οιτο", "~ῐ~οισθην", "~ῐ~οιντο";
    opt_pass_2: _, "~ῐ~οισθον", _;
    present_imperative_mid_2: "~ῐ~ου", _, "~ῐ~εσθε";
    present_imperative_mid_3: _, _, "~ῐ~εσθων";
    present_imperative_pass_2: _, _, "~ῐ~εσθε";
    present_imperative_pass_3: "~ῐ~εσθω", "~ῐ~εσθων", "~ῐ~εσθων";
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, derived, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, _, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_opt_mid_1: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: derived, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_pres: _, _, "~ῐ~εσθαι";
    infinitive_perf: _, derived, _;
    participle_pres: _, _, "~ῐ~ομενος";
    participle_aor: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Λειβω: 5 words (στειβω, λειβω, ἀμειβω, σεβω, στιλβω). Like Πῠρσαινω, except in 29 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λειβω", 5, "~βω", like Πῠρσαινω;
    stem lemma: "~β- like βᾰπτῐζω";
    stem imperfect: "~β- like ἐχω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Δηλεομαι: 5 words (ἡγεομαι, δηλεομαι, μῑμεομαι, δῐηγεομαι, μελεομαι). Like Μηκᾰομαι, except in 47 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 sg, ….
    conjugation!("δηλεομαι", 5, "~εομαι", like Μηκᾰομαι;
    stem pass_: "~ηθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ποιεω";
    stem pass: "~ηθ- like ἐχω";
    stem pluperfect: "~η- like ποιεω";
    ind_act_1: "~εομαι", _, _;
    ind_mid_1: "~ουμαι", _, "~ουμεθᾰ";
    ind_mid_2: "~ει|~ῃ", "~εισθον", _;
    ind_pass_2: "~ει", _, "~εισθε";
    ind_pass_3: "~ειται", _, "~ουνται";
    subj_mid_2: "~ῃ", "~ησθον", _;
    subj_pass_2: "~ῃ", _, "~ησθε";
    subj_pass_3: "~ηται", _, _;
    opt_mid_1: "~οιμην", _, "~οιμεθᾰ";
    opt_mid_2: "~οιο", _, "~οισθε";
    opt_mid_3: "~οιτο", "~οισθην", "~οιντο";
    opt_pass_2: _, "~οισθον", _;
    present_imperative_mid_2: "~ου", _, "~εισθε";
    present_imperative_mid_3: _, _, "~εισθων";
    present_imperative_pass_2: _, _, "~εισθε";
    present_imperative_pass_3: "~εισθω", "~εισθων", "~εισθων";
    imperfect_mid_1: "ἐ~ουμην", _, "ἐ~ουμεθᾰ";
    imperfect_mid_2: "ἐ~ου", "ἐ~εισθον", _;
    imperfect_mid_3: "ἐ~ειτο", _, "ἐ~ουντο";
    imperfect_pass_2: _, _, "ἐ~εισθε";
    imperfect_pass_3: _, "ἐ~εισθην", _;
    future_ind_mid_2: "~ησῃ|~ησει", _, _;
    perfect_subj_mid_3: _, _, "%ε~ημένοι ὦσῐ|%ε~ημένοι ὦσῐν";
    perfect_subj_pass_3: _, _, "%ε~ημένοι ὦσῐ";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~εισθαι";
    participle_pres: _, _, "~ουμενος";
    ),
    // Κηδευω: 5 words (ἀμορβευω, σκῡλευω, κῠβευω, κηδευω, τυμβευω). Like Μνημονευω, except in 27 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, ….
    conjugation!("κηδευω", 5, "~ω", like Μνημονευω;
    stem perfect_ind_act_1_sg: "~κ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~σ- like ἐλπω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Θλαω: 4 words (ἀγαλλιαω, θλαω, ἐλᾰω, νεᾰω). Like Πειρᾰω, except in 58 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_1 sg, aorist_subj_act_2 sg, aorist_subj_act_2 du, aorist_subj_act_3 sg, ….
    conjugation!("θλαω", 4, "~αω", like Πειρᾰω;
    stem future_ind_act_1_sg: "~ασ- like ἐχω";
    stem pass_: "~ασθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ασ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ασθητον- like ποιεω";
    stem pass: "~ασθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ακ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α- like ἐχω";
    stem pluperfect_act: "~ακειν- like ποιεω";
    stem pluperfect: "~α- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~ασω", _, _;
    aorist_subj_act_2: "~ασῃς", "~ασητον", _;
    aorist_subj_act_3: "~ασῃ", _, derived;
    aorist_subj_mid_1: _, _, "~ασωμεθᾰ";
    aorist_subj_mid_2: _, "~ασησθον", _;
    aorist_opt_act_1: "~ασαιμῐ", _, "~ασαιμεν";
    aorist_opt_act_2: "~ασειᾰς", "~ασαιτον", "~ασαιτε";
    aorist_opt_act_3: "~ασειε", "~ασαιτην", "~ασειᾰν";
    aorist_opt_mid_1: "~ασαιμην", _, _;
    aorist_imperative_act_2: _, "~ασᾰτον", _;
    aorist_imperative_act_3: _, _, "~ασᾰντων";
    aorist_imperative_mid_2: _, "~ασᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ασᾰσθων";
    perfect_ind_mid_2: "%ε~ασαι", "%ε~ασθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~ασθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ασο", _, "%ε~ασθε";
    perfect_imperative_mid_3: _, _, "%ε~ασθων";
    perfect_imperative_pass_2: _, _, "%ε~ασθε";
    perfect_imperative_pass_3: "%ε~ασθω", "%ε~ασθων", "%ε~ασθων";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    participle_aor: "~ασᾱς", "~ασᾰμενος", _;
    ),
    // Μηκᾰομαι2: 4 words (ἰᾰομαι, θεᾰομαι, ἀκροᾰομαι, αἰτῐᾰομαι). Like Μηκᾰομαι, except in 40 cells: ind_act_1 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_2 du, imperfect_pass_3 sg, ….
    conjugation!("μηκᾰομαι", 4, "~ᾰομαι", like Μηκᾰομαι;
    stem imperfect: "~- like μηκᾰομαι";
    stem future_ind_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass_: "~ᾱθησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱ- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~ᾱσ- like ἐλπω";
    ind_act_1: "~ᾰομαι", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_ind_mid_1: "~ᾱσᾰμην", _, _;
    aorist_ind_mid_2: "~ᾱσω", "~ᾱσᾰσθον", _;
    aorist_ind_pass_2: _, "~ᾱθητον", _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Κτῐζω: 4 words (σπιζω, φᾰντᾰζω, διστᾰζω, στᾰσῐᾰζω). Like Ψηφῐζω, except in 4 cells: future_ind_act_3 du, future_ind_mid_3 du, future_opt_act_2 pl, future_opt_act_3 pl.
    conjugation!("κτῐζω", 4, "~ζω", like Ψηφῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    ),
    // Περῐτρεχω: 4 words (περῐτρεχω, κᾰτᾰτρεχω, ἐπιτρεχω, ἀνατρεχω). Like Κορινθιαζομαι, except in 38 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_act_1 sg, ….
    conjugation!("περῐτρεχω", 4, "~τ~εχω", like Κορινθιαζομαι;
    stem lemma: "~τ~εχ- like ἐπιτρεχω";
    stem imperfect: "~ετ~εχ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~εθ~εξ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~θ~εξ- like ἐχω";
    stem perfect_ind_act_1_sg: "~δεδ~ᾰμηκ- like ἀνῐστημῐ";
    ind_act_3: _, derived, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, derived, _;
    subj_act_1: derived, _, _;
    subj_act_3: _, derived, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_pass_2: derived, _, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_2: derived, _, derived;
    present_imperative_mid_3: _, _, derived;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: "~δ~ᾰμουμαι", _, _;
    future_ind_mid_2: "~δ~ᾰμει", "~δ~ᾰμεισθον", _;
    future_opt_mid_1: "~δ~ᾰμοιμην", _, "~δ~ᾰμοιμεθᾰ";
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: _, _, derived;
    participle_pres: _, _, derived;
    ),
    // Εἰμῐ: 4 words (εἰμῐ, δῐδωμῐ, ἠμῐ, ὀλλῡμῐ). Like Σειμι, except in 29 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("εἰμῐ", 4, "~μῐ", like Σειμι;
    ind_act_1: "~μῐ", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: "~σῐ", _, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, derived, _;
    subj_act_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    imperfect_act_1: "~ν", _, derived;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: "~", _, derived;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Λοιπογρᾰφεω: 4 words (λοιπογρᾰφεω, τερᾰτουργεω, δογμᾰτοποιεω, πᾰθεω). Like Λᾰγοθηρεω, except in 57 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λοιπογρᾰφεω", 4, "~ᾰ~εω", like Λᾰγοθηρεω;
    stem lemma: "~α~- like ποιεω";
    stem future_ind_act_1_sg: "~α~ησ- like ποιεω";
    stem pass_: "~α~ηθησ- like χρημᾰτῐζω";
    stem aorist_subj_act_1_sg: "~α~ησ- like ποιεω";
    stem pass: "~α~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~α~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~η- like ποιεω";
    stem perfect_ind_mid_2_sg: "~α~ησ- like βουλευω";
    stem pluperfect_act: "~α~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ψᾱω: 4 words (δῐψᾱω, νᾱω, ψᾱω, σμᾰω). Like Νῑκαω, except in 86 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ψᾱω", 4, "~ᾱω", like Νῑκαω;
    stem perfect_ind_mid_1_sg: "~η- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~ησ- like σκοπεω";
    ind_act_2: "~ῃς", "~ητον", _;
    ind_act_3: "~ῃ", _, _;
    ind_mid_2: "~ῃ", _, _;
    ind_mid_3: _, "~ησθον", _;
    ind_pass_2: _, "~ησθον", "~ησθε";
    ind_pass_3: "~ηται", "~ησθον", _;
    subj_act_2: "~ῃς", _, _;
    subj_act_3: "~ῃ", "~ητον", _;
    subj_mid_2: _, "~ησθον", _;
    subj_pass_2: _, _, "~ησθε";
    subj_pass_3: "~ηται", _, _;
    present_imperative_act_2: "~η", _, "~ητε";
    present_imperative_mid_2: _, "~ησθον", "~ησθε";
    present_imperative_mid_3: _, _, "~ησθων";
    present_imperative_pass_2: _, "~ησθον", "~ησθε";
    present_imperative_pass_3: "~ησθω", "~ησθων", "~ησθων";
    imperfect_act_2: "ἐ~ης", _, "ἐ~ητε";
    imperfect_act_3: "ἐ~η", _, _;
    imperfect_mid_3: "ἐ~ητο", _, _;
    imperfect_pass_2: _, "ἐ~ησθον", "ἐ~ησθε";
    imperfect_pass_3: _, "ἐ~ησθην", _;
    future_ind_mid_2: "~ησῃ", _, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: "~ην", _, "~ησθαι";
    infinitive_perf: derived, _, derived;
    ),
    // Βᾰθῠνω: 4 words (βᾰρῠνω, βᾰθῠνω, πλᾰτῠνω, βρᾰδῠνω). Like Ποιμαινω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("βᾰθῠνω", 4, "~ᾰ~ῠνω", like Ποιμαινω;
    stem lemma: "~ᾰ~ῠν- like βᾰπτῐζω";
    stem imperfect: "~ᾰ~ῠν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰ~ῠν- like φαινω";
    stem aorist_ind_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ῡνθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem pass: "~ᾰ~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εβᾱ~ῠγκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~εβᾰ~ῡσ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εβᾰ~ῡσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Κολᾰπτω: 4 words (κλεπτω, κᾰλῠπτω, ῥῑπτω, κολᾰπτω). Like Θρῠπτω, except in 18 cells: perfect_ind_act_1 sg, perfect_ind_act_3 du, perfect_ind_mid_3 pl, perfect_subj_act_3 du, perfect_opt_act_1 pl, perfect_opt_act_2 sg, ….
    conjugation!("κολᾰπτω", 4, "~πτω", like Θρῠπτω;
    stem pass_: "~φθησ- like χρημᾰτῐζω";
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~πᾰται";
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    infinitive_perf: derived, _, _;
    ),
    // Φῡρω: 4 words (σῡρω, τῡφω, ἐκλυτροω, φῡρω). Like Ποιμαινω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("φῡρω", 4, "~ῡ~ω", like Ποιμαινω;
    stem lemma: "~ῡ~- like βουλευω";
    stem imperfect: "~ῡ~- like βουλευω";
    stem future_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~θητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~σ- like ἐχω";
    stem pass: "~ῠ~θ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠ~- like χεω";
    stem perfect_ind_mid_2_sg: "~ῠ~- like φαινω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Ᾰϊω: 4 words (ᾰρπᾰζω, ᾰρτῡω, ᾰϊω, ᾰλλᾰξειω). Like Τᾰσσω, except in 136 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ᾰϊω", 4, "ᾰ~ω", like Τᾰσσω;
    stem aorist_ind_act_1_sg: "~σ- like ᾰϊω";
    stem aorist_subj_act_1_sg: "~σ- like ᾰϊω";
    stem perfect_ind_act_1_sg: "~κ- like ᾰϊω";
    ind_act_1: "ἀ~ω", _, "ἀ~ομεν";
    ind_act_2: "ἀ~εις", "ἀ~ετον", _;
    ind_act_3: "ἀ~ει", _, "ἀ~ουσῐ|ἀ~ουσῐν";
    ind_mid_1: "ἀ~ομαι", _, "ἀ~ομεθᾰ";
    ind_mid_2: "ἀ~ῃ|ἀ~ει", _, _;
    ind_mid_3: _, "ἀ~εσθον", _;
    ind_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    ind_pass_3: "ἀ~εται", "ἀ~εσθον", "ἀ~ονται";
    subj_act_1: _, _, "ἀ~ωμεν";
    subj_act_2: "ἀ~ῃς", _, _;
    subj_act_3: "ἀ~ῃ", "ἀ~ητον", "ἀ~ωσῐ|ἀ~ωσῐν";
    subj_mid_1: "ἀ~ωμαι", _, _;
    subj_mid_2: _, "ἀ~ησθον", _;
    subj_pass_1: _, _, "ἀ~ωμεθᾰ";
    subj_pass_2: _, _, "ἀ~ησθε";
    subj_pass_3: "ἀ~ηται", _, "ἀ~ωνται";
    opt_act_1: "ἀ~οιμῐ", _, "ἀ~οιμεν";
    opt_act_2: "ἀ~οις", "ἀ~οιτον", _;
    opt_act_3: "ἀ~οι", "ἀ~οιτην", _;
    opt_mid_1: "ἀ~οιμην", _, "ἀ~οιμεθᾰ";
    opt_mid_2: "ἀ~οιο", _, "ἀ~οισθε";
    opt_mid_3: "ἀ~οιτο", "ἀ~οισθην", "ἀ~οιντο";
    opt_pass_2: _, "ἀ~οισθον", _;
    present_imperative_act_2: "ἀ~ε", _, "ἀ~ετε";
    present_imperative_act_3: _, _, "ἀ~οντων";
    present_imperative_mid_2: "ἀ~ου", "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_mid_3: _, _, "ἀ~εσθων";
    present_imperative_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_pass_3: "ἀ~εσθω", "ἀ~εσθων", "ἀ~εσθων";
    imperfect_act_1: "η~ον", _, _;
    imperfect_act_2: "η~ες", _, "η~ετε";
    imperfect_act_3: "η~ε|η~εν", _, _;
    imperfect_mid_1: "η~ομην", _, "η~ομεθᾰ";
    imperfect_mid_2: "η~ου", _, _;
    imperfect_mid_3: "η~ετο", _, "η~οντο";
    imperfect_pass_2: _, "η~εσθον", "η~εσθε";
    imperfect_pass_3: _, "η~εσθην", _;
    future_ind_act_1: "ἀ~σω", _, "ἀ~σομεν";
    future_ind_act_2: "ἀ~σεις", "ἀ~σετον", _;
    future_ind_act_3: _, _, "ἀ~σουσῐ";
    future_ind_mid_1: "ἀ~σομαι", _, _;
    future_ind_mid_2: "ἀ~σῃ", "ἀ~σεσθον", _;
    future_ind_pass_1: "ἀ~θησομαι", _, _;
    future_ind_pass_3: _, "ἀ~θησεσθον", _;
    future_opt_act_1: "ἀ~σοιμῐ", _, "ἀ~σοιμεν";
    future_opt_act_2: "ἀ~σοις", "ἀ~σοιτον", _;
    future_opt_act_3: "ἀ~σοι", "ἀ~σοιτην", _;
    future_opt_mid_1: "ἀ~σοιμην", _, "ἀ~σοιμεθᾰ";
    aorist_ind_pass_2: _, "η~θητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: "ἀ~θω", _, _;
    aorist_subj_pass_3: _, "ἀ~θητον", _;
    aorist_imperative_pass_2: "ἀ~θητῐ", "ἀ~θητον", "ἀ~θητε";
    perfect_ind_mid_1: "η~μαι", _, _;
    perfect_ind_mid_2: "η~σαι", "η~σθον", _;
    perfect_ind_mid_3: "η~ται", _, "η~νται";
    perfect_ind_pass_1: _, _, "η~μεθᾰ";
    perfect_ind_pass_2: _, _, "η~σθε";
    perfect_subj_mid_1: _, _, "η~μένοι ὦμεν";
    perfect_subj_mid_2: "η~μένος ᾖς", "η~μένω ἦτον", "η~μένοι ἦτε";
    perfect_subj_mid_3: "η~μένος ᾖ", _, "η~μένοι ὦσῐ";
    perfect_subj_pass_1: "η~μένος ὦ", _, _;
    perfect_opt_mid_1: "η~μένος εἴην", _, "η~μένοι εἴημεν";
    perfect_opt_mid_2: "η~μένος εἴης", "η~μένω εἴητον", "η~μένοι εἴητε";
    perfect_opt_mid_3: "η~μένος εἴη", "η~μένω εἰήτην", "η~μένοι εἴησᾰν";
    perfect_imperative_mid_2: "η~σο", _, "η~σθε";
    perfect_imperative_mid_3: _, _, "η~σθων";
    perfect_imperative_pass_2: _, _, "η~σθε";
    perfect_imperative_pass_3: "η~σθω", "η~σθων", "η~σθων";
    pluperfect_act_1: "η~κειν", _, _;
    pluperfect_mid_1: _, _, "η~μεθᾰ";
    pluperfect_mid_2: "η~σο", "η~σθον", _;
    pluperfect_mid_3: "η~το", _, "η~ντο";
    pluperfect_pass_1: "η~μην", _, _;
    pluperfect_pass_2: _, _, "η~σθε";
    pluperfect_pass_3: _, "η~σθην", _;
    infinitive_pres: "ἀ~ειν", _, "ἀ~εσθαι";
    infinitive_fut: "ἀ~σειν", _, _;
    infinitive_perf: _, "η~σθαι", _;
    participle_pres: "ἀ~ων", _, "ἀ~ομενος";
    participle_perf: _, _, "η~μενος";
    ),
    // Φρᾰζω: 3 words (φρᾰζω, θαυμᾰζω, χειμᾰζω). Like Πειρᾰζω, except in 5 cells: pluperfect_pass_1 pl, pluperfect_pass_2 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("φρᾰζω", 3, "~ζω", like Πειρᾰζω;
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ἡκω: 3 words (ἡκω, εἰκω, τεθνηκω). Like Δῐωκω, except in 48 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("ἡκω", 3, "~κω", like Δῐωκω;
    stem imperfect: "~κ- like δῐᾰβαινω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐλπω";
    stem perfect_ind_act_1_sg: "~κ- like ἀνῐστημῐ";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_act_1: "~κειν", _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Τρεπω: 3 words (τρεπω, ρρεπω, πρεπω). Like Ληγω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("τρεπω", 3, "~επω", like Ληγω;
    stem lemma: "~επ- like βᾰπτῐζω";
    stem imperfect: "~επ- like ἐχω";
    stem future_ind_act_1_sg: "~εψ- like ἐχω";
    stem pass_: "~απησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~εψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~εφθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~εψ- like ἐχω";
    stem pass: "~εφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~οφ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α- like τρῑβω";
    stem pluperfect_act: "~οφειν- like ποιεω";
    stem pluperfect: "~α- like τρῑβω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: "%ε~αψαι", "%ε~αφθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~αφθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~αψο", _, "%ε~αφθε";
    perfect_imperative_mid_3: _, _, "%ε~αφθων";
    perfect_imperative_pass_2: _, _, "%ε~αφθε";
    perfect_imperative_pass_3: "%ε~αφθω", "%ε~αφθων", "%ε~αφθων";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~ᾱφθαι", _;
    ),
    // Ἐργω: 3 words (ἐργω, εἰργω, κᾰτειργω). Like Ληγω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ἐργω", 3, "~γω", like Ληγω;
    stem lemma: "~γ- like βουλευω";
    stem imperfect: "~γ- like δῐᾰβαινω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_ind_pass_2: _, "~χθητον", _;
    perfect_ind_mid_1: "~γμαι", _, _;
    perfect_ind_mid_2: "~ξαι", "~χθον", _;
    perfect_ind_mid_3: "~κται", _, "~χᾰται";
    perfect_ind_pass_1: _, _, "~γμεθᾰ";
    perfect_ind_pass_2: _, _, "~χθε";
    perfect_subj_mid_1: _, _, "~γμένοι ὦμεν";
    perfect_subj_mid_2: "~γμένος ᾖς", "~γμένω ἦτον", "~γμένοι ἦτε";
    perfect_subj_mid_3: "~γμένος ᾖ", _, "~γμένοι ὦσῐ";
    perfect_subj_pass_1: "~γμένος ὦ", _, _;
    perfect_opt_mid_1: "~γμένος εἴην", _, "~γμένοι εἴημεν";
    perfect_opt_mid_2: "~γμένος εἴης", "~γμένω εἴητον", "~γμένοι εἴητε";
    perfect_opt_mid_3: "~γμένος εἴη", "~γμένω εἰήτην", "~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: "~ξο", _, "~χθε";
    perfect_imperative_mid_3: _, _, "~χθων";
    perfect_imperative_pass_2: _, _, "~χθε";
    perfect_imperative_pass_3: "~χθω", "~χθων", "~χθων";
    pluperfect_mid_1: _, _, "~γμεθᾰ";
    pluperfect_mid_2: "~ξο", "~χθον", _;
    pluperfect_mid_3: "~κτο", _, "~χᾰτο";
    pluperfect_pass_1: "~γμην", _, _;
    pluperfect_pass_2: _, _, "~χθε";
    pluperfect_pass_3: _, "~χθην", _;
    infinitive_perf: _, "~χθαι", _;
    participle_perf: _, _, "~γμενος";
    ),
    // Εὐλαβεομαι: 3 words (πλουτοκρᾰτεομαι, δημοκρᾰτεομαι, εὐλαβεομαι). Like Λᾰγοθηρεω, except in 38 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("εὐλαβεομαι", 3, "~ᾰ~εομαι", like Λᾰγοθηρεω;
    stem imperfect: "~ᾰ~- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ηθητον- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~η- like ποιεω";
    stem perfect_ind_mid_2_sg: "~α~ησ- like βουλευω";
    stem pluperfect_act: "~ᾰ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~η- like ποιεω";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Γρᾰφω: 3 words (γρᾰφω, ἐρεφω, γλῠφω). Like Δᾰπτω, except in 80 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("γρᾰφω", 3, "~φω", like Δᾰπτω;
    stem lemma: "~φ- like ἐχω";
    stem imperfect: "~φ- like ἐχω";
    stem pass_: "~φησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φ- like ἀειρω";
    stem perfect_ind_act_1_sg: "~φ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like τρῑβω";
    stem pluperfect_act: "~φειν- like ποιεω";
    stem pluperfect: "~- like τρῑβω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_2: "~ψῃ", _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: derived, _, _;
    future_perfect_ind_mid_3: _, derived, _;
    future_perfect_ind_pass_1: _, _, derived;
    future_perfect_ind_pass_2: derived, derived, derived;
    future_perfect_ind_pass_3: derived, derived, derived;
    future_perfect_opt_pass_1: derived, _, derived;
    future_perfect_opt_pass_2: derived, derived, derived;
    future_perfect_opt_pass_3: derived, derived, derived;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Πῑαινω: 3 words (μᾰραινω, πημαινω, πῑαινω). Like Περαινω, except in 8 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("πῑαινω", 3, "~αινω", like Περαινω;
    stem imperfect: "~αιν- like ποιμαινω";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    ),
    // Ἐρωτᾰω: 3 words (ἐρωτᾰω, ἐρευνᾰω, ἐμπολᾰω). Like Ληγω, except in 112 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐρωτᾰω", 3, "ἐ~ᾰω", like Ληγω;
    stem future_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem pass: "~ηθ- like ὠνεομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐρωτᾰω";
    stem perfect_ind_mid_2_sg: "~ησ- like ἐρωτᾰω";
    stem pluperfect: "~η- like ἐρωτᾰω";
    ind_act_1: "ἐ~ω", _, "ἐ~ωμεν";
    ind_act_2: "ἐ~ᾳς", "ἐ~ᾱτον", _;
    ind_act_3: "ἐ~ᾳ", _, "ἐ~ωσῐ|ἐ~ωσῐν";
    ind_mid_1: "ἐ~ωμαι", _, "ἐ~ωμεθᾰ";
    ind_mid_2: "ἐ~ᾳ", _, _;
    ind_mid_3: _, "ἐ~ᾱσθον", _;
    ind_pass_2: _, "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    ind_pass_3: "ἐ~ᾱται", "ἐ~ᾱσθον", "ἐ~ωνται";
    subj_act_1: _, _, "ἐ~ωμεν";
    subj_act_2: "ἐ~ᾳς", _, _;
    subj_act_3: "ἐ~ᾳ", "ἐ~ᾱτον", "ἐ~ωσῐ|ἐ~ωσῐν";
    subj_mid_1: "ἐ~ωμαι", _, _;
    subj_mid_2: _, "ἐ~ᾱσθον", _;
    subj_pass_1: _, _, "ἐ~ωμεθᾰ";
    subj_pass_2: _, _, "ἐ~ᾱσθε";
    subj_pass_3: "ἐ~ᾱται", _, "ἐ~ωνται";
    opt_act_1: "ἐ~ῳην|ἐ~ῳμῐ", _, "ἐ~ῳμεν|ἐ~ῳημεν";
    opt_act_2: "ἐ~ῳης|ἐ~ῳς", "ἐ~ῳτον|ἐ~ῳητον", "ἐ~ῳτε|ἐ~ῳητε";
    opt_act_3: "ἐ~ῳη|ἐ~ῳ", "ἐ~ῳτην|ἐ~ῳητην", "ἐ~ῳεν|ἐ~ῳησᾰν";
    opt_mid_1: "ἐ~ῳμην", _, "ἐ~ῳμεθᾰ";
    opt_mid_2: "ἐ~ῳο", _, "ἐ~ῳσθε";
    opt_mid_3: "ἐ~ῳτο", "ἐ~ῳσθην", "ἐ~ῳντο";
    opt_pass_2: _, "ἐ~ῳσθον", _;
    present_imperative_act_2: "ἐ~ᾱ", _, "ἐ~ᾱτε";
    present_imperative_act_3: _, _, "ἐ~ωντων";
    present_imperative_mid_2: "ἐ~ω", "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    present_imperative_mid_3: _, _, "ἐ~ᾱσθων";
    present_imperative_pass_2: _, "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    present_imperative_pass_3: "ἐ~ᾱσθω", "ἐ~ᾱσθων", "ἐ~ᾱσθων";
    imperfect_act_1: "ἠ~ων", _, _;
    imperfect_act_2: "ἠ~ᾱς", _, "ἠ~ᾱτε";
    imperfect_act_3: "ἠ~ᾱ", _, _;
    imperfect_mid_1: "ἠ~ωμην", _, "ἠ~ωμεθᾰ";
    imperfect_mid_2: "ἠ~ω", _, _;
    imperfect_mid_3: "ἠ~ᾱτο", _, "ἠ~ωντο";
    imperfect_pass_2: _, "ἠ~ᾱσθον", "ἠ~ᾱσθε";
    imperfect_pass_3: _, "ἠ~ᾱσθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἐ~ηθησομαι", _, _;
    future_ind_pass_3: _, "ἐ~ηθησεσθον", _;
    aorist_ind_pass_2: _, "ἠ~ηθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἠ~ημαι", _, _;
    perfect_ind_mid_3: "ἠ~ηται", derived, "ἠ~ηνται";
    perfect_ind_pass_1: _, _, "ἠ~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_mid_1: _, _, "ἠ~ημένοι ὦμεν";
    perfect_subj_mid_2: "ἠ~ημένος ᾖς", "ἠ~ημένω ἦτον", "ἠ~ημένοι ἦτε";
    perfect_subj_mid_3: "ἠ~ημένος ᾖ", _, "ἠ~ημένοι ὦσῐ";
    perfect_subj_pass_1: "ἠ~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ἠ~ημένος εἴην", _, "ἠ~ημένοι εἴημεν";
    perfect_opt_mid_2: "ἠ~ημένος εἴης", "ἠ~ημένω εἴητον", "ἠ~ημένοι εἴητε";
    perfect_opt_mid_3: "ἠ~ημένος εἴη", "ἠ~ημένω εἰήτην", "ἠ~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἠ~ηκειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: "ἐ~ᾱν", _, "ἐ~ᾱσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "ἐ~ων", _, "ἐ~ωμενος";
    participle_perf: _, _, "ἠ~ημενος";
    ),
    // Ἀνᾰζω: 3 words (ζω, ἀποζω, ἀνᾰζω). Like Εἰμῐ, except in 34 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀνᾰζω", 3, "~ω", like Εἰμῐ;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
    ind_act_1: "~ω", _, "~ωμεν";
    ind_act_2: "~ῃς", "~ητον", _;
    ind_act_3: "~ῃ", _, "~ωσῐ|~ωσῐν";
    subj_act_1: _, _, "~ωμεν";
    subj_act_2: "~ῃς", "~ητον", _;
    subj_act_3: "~ῃ", _, "~ωσῐ|~ωσῐν";
    opt_act_1: "~ῳην|~ῳμῐ", _, "~ῳμεν|~ῳημεν";
    opt_act_2: "~ῳης|~ῳς", "~ῳτον|~ῳητον", "~ῳτε|~ῳητε";
    opt_act_3: "~ῳη|~ῳ", "~ῳτην|~ῳητην", "~ῳεν|~ῳησᾰν";
    present_imperative_act_2: "~η", _, "~ητε";
    present_imperative_act_3: _, _, "~ωντων";
    imperfect_act_1: "ἐ~ων", _, "ἐ~ωμεν";
    imperfect_act_2: "ἐ~ης", _, "ἐ~ητε";
    imperfect_act_3: "ἐ~η", _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: "~ην", _, _;
    participle_pres: "~ων", _, _;
    ),
    // Γελᾰω: 3 words (σπᾰω, κλᾰω, γελᾰω). Like Νῑκαω, except in 50 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, perfect_ind_act_1 sg, ….
    conjugation!("γελᾰω", 3, "~ᾰω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass_: "~ᾰσθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass: "~ᾰσθ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ᾰσ- like βουλευω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "%ε~ᾰσμαι", _, _;
    perfect_ind_mid_3: "%ε~ᾰσται", derived, "%ε~ᾰσᾰται";
    perfect_ind_pass_1: _, _, "%ε~ᾰσμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_1: _, _, "%ε~ᾰσμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~ᾰσμένος ᾖς", "%ε~ᾰσμένω ἦτον", "%ε~ᾰσμένοι ἦτε";
    perfect_subj_mid_3: "%ε~ᾰσμένος ᾖ", _, "%ε~ᾰσμένοι ὦσῐ|%ε~ᾰσμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~ᾰσμένος ὦ", _, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_mid_1: "%ε~ᾰσμένος εἴην", _, "%ε~ᾰσμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~ᾰσμένος εἴης", "%ε~ᾰσμένω εἴητον", "%ε~ᾰσμένοι εἴητε";
    perfect_opt_mid_3: "%ε~ᾰσμένος εἴη", "%ε~ᾰσμένω εἰήτην", "%ε~ᾰσμένοι εἴησᾰν";
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: derived, _, derived;
    participle_perf: _, _, "%ε~ᾰσμενος";
    ),
    // Μᾰρνᾰμαι: 3 words (ἐρᾰμαι, μᾰρνᾰμαι, ἀγᾰμαι). Like Εἰμῐ, except in 42 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ….
    conjugation!("μᾰρνᾰμαι", 3, "~ᾰμαι", like Εἰμῐ;
    stem imperfect: "~ᾰ- like ἐρᾰμαι";
    ind_act_1: "~ᾰμαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "~ᾰμαι", _, "~ᾰμεθᾰ";
    ind_mid_2: "~ᾰσαι", "~ᾰσθον", _;
    ind_pass_2: _, _, "~ᾰσθε";
    ind_pass_3: "~ᾰται", _, "~ᾰνται";
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~ῃ", "~ησθον", _;
    subj_pass_1: _, _, "~ωμεθᾰ";
    subj_pass_2: "~ῃ", _, "~ησθε";
    subj_pass_3: "~ηται", _, "~ωνται";
    opt_mid_1: "~αιμην", _, "~αιμεθᾰ";
    opt_mid_2: "~αιο", _, "~αισθε";
    opt_mid_3: "~αιτο", "~αισθην", "~αιντο";
    opt_pass_2: _, "~αισθον", _;
    present_imperative_mid_2: "~ᾰσο", _, "~ᾰσθε";
    present_imperative_mid_3: _, _, "~ᾰσθων";
    present_imperative_pass_2: _, _, "~ᾰσθε";
    present_imperative_pass_3: "~ᾰσθω", "~ᾰσθων", "~ᾰσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~ᾰσθαι";
    participle_pres: _, _, "~ᾰμενος";
    ),
    // Ἐπαινεω: 3 words (ἐπαινεω, καταπαιδεραστεω, πᾰραινεω). Like Λοιπογρᾰφεω, except in 81 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ἐπαινεω", 3, "~α~εω", like Λοιπογρᾰφεω;
    stem lemma: "~α~- like ἐπῐκᾰλεω";
    stem imperfect: "~ε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~α~εσ- like ἐχω";
    stem pass_: "~α~εθησησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~εσ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~α~εσ- like ἐχω";
    stem pass: "~α~εθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~α%ε~ηκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~α%ε~η- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~α%ε~ησ- like ἐλπω";
    stem pluperfect: "~ε%ε~η- like ἀνῐστημῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_act_2: _, _, derived;
    opt_act_3: _, _, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_ind_pass_2: _, "~ε~εθητον", _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ε%ε~ηκειν", _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κῠβισταω: 3 words (μεριμναω, κῠβισταω, λιστραω). Like Κορινθιαζομαι, except in 59 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, ….
    conjugation!("κῠβισταω", 3, "~ι~αω", like Κορινθιαζομαι;
    stem lemma: "~ῐ~- like φοιτᾰω";
    stem imperfect: "~ῐ~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῐ~η- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ῐ~ησ- like βουλευω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Φλῡω: 3 words (πτῡω, μῡω, φλῡω). Like Λῡω, except in 50 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, ….
    conjugation!("φλῡω", 3, "~ῡω", like Λῡω;
    stem future_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσ- like ποιεω";
    stem perfect_ind_act_1_sg: "~εμῡκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~εμῡ- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~εμῡσ- like φλῡω";
    stem pluperfect: "~εμῠ- like σκοπεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἐ~εμῠκειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Θλῑβω: 3 words (τρῑβω, θλῑβω, φλῑβω). Like Τᾰσσω, except in 85 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("θλῑβω", 3, "~ῑβω", like Τᾰσσω;
    stem lemma: "~ῑβ- like βουλευω";
    stem imperfect: "~ῑβ- like βουλευω";
    stem future_ind_act_1_sg: "~ιψ- like ποιεω";
    stem pass_: "~ῐβησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ιψ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ιφθητον- like ποιεω";
    stem pass: "~ιφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐφ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῑ- like τρῑβω";
    stem perfect_ind_mid_2_sg: "~ῑ- like πεμπω";
    stem pluperfect_act: "~ῐφ- like χρημᾰτῐζω";
    stem pluperfect: "~ῐ- like τρῑβω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~ιψω", _, _;
    aorist_subj_act_2: "~ιψῃς", "~ιψητον", _;
    aorist_subj_act_3: "~ιψῃ", _, "~ιψωσῐ|~ιψωσῐν";
    aorist_subj_mid_1: _, _, "~ιψωμεθᾰ";
    aorist_subj_mid_2: _, "~ιψησθον", _;
    aorist_opt_act_1: "~ιψαιμῐ", _, "~ιψαιμεν";
    aorist_opt_act_2: "~ιψειᾰς|~ιψαις", "~ιψαιτον", "~ιψαιτε";
    aorist_opt_act_3: "~ιψειε|~ιψειεν|~ιψαι", "~ιψαιτην", "~ιψειᾰν|~ιψαιεν";
    aorist_opt_mid_1: "~ιψαιμην", _, _;
    aorist_imperative_act_2: "~ῑψον", "~ιψᾰτον", _;
    aorist_imperative_act_3: _, _, "~ιψᾰντων";
    aorist_imperative_mid_2: "~ῑψαι", "~ιψᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ιψᾰσθων";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑψαι", _, _;
    infinitive_perf: _, _, derived;
    participle_aor: "~ιψᾱς", "~ιψᾰμενος", _;
    ),
    // Κᾰτεχω: 3 words (μετεχω, κᾰτεχω, ἀντεχω). Like Πῠρσαινω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("κᾰτεχω", 3, "~τεχω", like Πῠρσαινω;
    stem lemma: "~τεχ- like βουλευω";
    stem imperfect: "~τειχ- like ἐλπω";
    stem future_ind_act_1_sg: "~θεξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~τεσχ- like ἀντεχω";
    stem aorist_subj_act_1_sg: "~τᾰσχ- like ἀναιρεω";
    stem perfect_ind_act_1_sg: "~τεσχηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~τεσχη- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~τεσχησ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Ἀφῐστημῐ: 3 words (ἐφῐστημῐ, ἀφῐστημῐ, ὑφῐστημῐ).
    conjugation!("ἀφῐστημῐ", 3, "~φῐ~ημῐ";
    stem imperfect: "~φῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~πο~ησ- like ποιεω";
    stem pass_: "~πο~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~πε~- like ἐφῐστημῐ";
    stem aorist_subj_act_1_sg: "~πο~- like ἐφῐστημῐ";
    stem pass: "~πο~ᾰθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~φε~- like ἐφῐστημῐ";
    stem perfect_ind_mid_1_sg: "~φε~ᾰ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~φε~- like ἐφῐστημῐ";
    ind_act_1: "~φῐ~ημῐ", _, "~φῐ~ᾰμεν";
    ind_act_2: "~φῐ~ης", "~φῐ~ᾰτον", _;
    ind_act_3: "~φῐ~ησῐ|~φῐ~ησῐν", _, "~φῐ~ᾱσῐ|~φῐ~ᾱσῐν";
    ind_mid_1: "~φῐ~ᾰμαι", _, "~φῐ~ᾰμεθᾰ";
    ind_mid_2: "~φῐ~ᾰσαι", _, _;
    ind_mid_3: _, "~φῐ~ᾰσθον", _;
    ind_pass_2: _, "~φῐ~ᾰσθον", "~φῐ~ᾰσθε";
    ind_pass_3: "~φῐ~ᾰται", "~φῐ~ᾰσθον", "~φῐ~ᾰνται";
    subj_act_1: "~φῐ~ω", _, "~φῐ~ωμεν";
    subj_act_2: "~φῐ~ῃς", _, _;
    subj_act_3: "~φῐ~ῃ", "~φῐ~ητον", "~φῐ~ωσῐ|~φῐ~ωσῐν";
    subj_mid_1: "~φῐ~ωμαι", _, _;
    subj_mid_2: _, "~φῐ~ησθον", _;
    subj_pass_1: _, _, "~φῐ~ωμεθᾰ";
    subj_pass_2: _, _, "~φῐ~ησθε";
    subj_pass_3: "~φῐ~ηται", _, "~φῐ~ωνται";
    opt_act_1: "~φῐ~αιην", _, "~φῐ~αιμεν|~φῐ~αιημεν";
    opt_act_2: "~φῐ~αιης", "~φῐ~αιτον|~φῐ~αιητον", "~φῐ~αιτε|~φῐ~αιητε";
    opt_act_3: "~φῐ~αιη", "~φῐ~αιτην|~φῐ~αιητην", "~φῐ~αιεν|~φῐ~αιησᾰν";
    opt_mid_1: "~φῐ~αιμην", _, "~φῐ~αιμεθᾰ";
    opt_mid_2: "~φῐ~αιο", _, "~φῐ~αισθε";
    opt_mid_3: "~φῐ~αιτο", "~φῐ~αισθην", "~φῐ~αιντο";
    opt_pass_2: _, "~φῐ~αισθον", _;
    present_imperative_act_2: "~φῐ~η", _, "~φῐ~ᾰτε";
    present_imperative_act_3: _, _, "~φῐ~ᾰντων";
    present_imperative_mid_2: "~φῐ~ᾰσο|~φῐ~ω", "~φῐ~ᾰσθον", "~φῐ~ᾰσθε";
    present_imperative_mid_3: _, _, "~φῐ~ᾰσθων";
    present_imperative_pass_2: _, "~φῐ~ᾰσθον", "~φῐ~ᾰσθε";
    present_imperative_pass_3: "~φῐ~ᾰσθω", "~φῐ~ᾰσθων", "~φῐ~ᾰσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~πε~ᾰθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~φε~ηκειν", _, _;
    future_perfect_ind_act_1: "~φε~ηξω", _, "~φε~ηξομεν";
    future_perfect_ind_act_2: "~φε~ηξεις", "~φε~ηξετον", "~φε~ηξετε";
    future_perfect_ind_act_3: "~φε~ηξει", _, "~φε~ηξουσῐ|~φε~ηξουσῐν";
    future_perfect_ind_pass_1: derived, _, _;
    future_perfect_ind_pass_2: derived, _, _;
    future_perfect_opt_act_1: "~φε~ηξοιμῐ", _, "~φε~ηξοιμεν";
    future_perfect_opt_act_2: "~φε~ηξοις", "~φε~ηξοιτον", "~φε~ηξοιτε";
    future_perfect_opt_act_3: "~φε~ηξοι", "~φε~ηξοιτην", "~φε~ηξοιεν";
    infinitive_pres: "~φῐ~ᾰναι", _, "~φῐ~ᾰσθαι";
    infinitive_perf: _, _, derived;
    infinitive_futp: "~φε~ηξειν", _, _;
    participle_pres: "~φῐ~ᾱς", _, "~φῐ~ᾰμενος";
    participle_futp: "~φε~ηξων", _, _;
    ),
    // Δρᾰσσομαι: 3 words (πλῐσσομαι, δρᾰσσομαι, μῠσσομαι). Like Εἰμῐ, except in 64 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ….
    conjugation!("δρᾰσσομαι", 3, "~σσομαι", like Εἰμῐ;
    stem aorist_ind_act_1_sg: "~ξ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ξ- like ἑπομαι";
    ind_act_1: "~σσομαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "~σσομαι", _, "~σσομεθᾰ";
    ind_mid_2: "~σσῃ|~σσει", "~σσεσθον", _;
    subj_mid_1: "~σσωμαι", _, _;
    subj_mid_2: "~σσῃ", "~σσησθον", _;
    opt_mid_1: "~σσοιμην", _, "~σσοιμεθᾰ";
    opt_mid_2: "~σσοιο", _, "~σσοισθε";
    opt_mid_3: "~σσοιτο", "~σσοισθην", "~σσοιντο";
    present_imperative_mid_2: "~σσου", _, "~σσεσθε";
    present_imperative_mid_3: _, _, "~σσεσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: "ἐ~σσομην", _, "ἐ~σσομεθᾰ";
    imperfect_mid_2: "ἐ~σσου", "ἐ~σσεσθον", _;
    imperfect_mid_3: "ἐ~σσετο", _, "ἐ~σσοντο";
    future_ind_mid_1: "~ξομαι", _, _;
    future_ind_mid_2: "~ξῃ|~ξει", "~ξεσθον", _;
    future_opt_mid_1: "~ξοιμην", _, "~ξοιμεθᾰ";
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~γμαι", _, _;
    perfect_ind_mid_2: "%ε~ξαι", "%ε~χθον", _;
    perfect_ind_mid_3: "%ε~κται", _, "%ε~χᾰται";
    perfect_ind_pass_1: _, _, "%ε~γμεθᾰ";
    perfect_ind_pass_2: _, _, "%ε~χθε";
    perfect_subj_mid_1: _, _, "%ε~γμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~γμένος ᾖς", "%ε~γμένω ἦτον", "%ε~γμένοι ἦτε";
    perfect_subj_mid_3: "%ε~γμένος ᾖ", _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~γμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~γμένος εἴην", _, "%ε~γμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~γμένος εἴης", "%ε~γμένω εἴητον", "%ε~γμένοι εἴητε";
    perfect_opt_mid_3: "%ε~γμένος εἴη", "%ε~γμένω εἰήτην", "%ε~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: "%ε~ξο", _, "%ε~χθε";
    perfect_imperative_mid_3: _, _, "%ε~χθων";
    perfect_imperative_pass_2: _, _, "%ε~χθε";
    perfect_imperative_pass_3: "%ε~χθω", "%ε~χθων", "%ε~χθων";
    infinitive_perf: _, "%ε~χθαι", _;
    participle_perf: _, _, "%ε~γμενος";
    ),
    // Πᾰρᾰκᾰλεω: 3 words (πᾰρᾰκᾰλεω, ἀνᾰκᾰλεω, κᾰτᾰκᾰλεω). Like Πεμπω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("πᾰρᾰκᾰλεω", 3, "~ᾰκᾰ~εω", like Πεμπω;
    stem lemma: "~ᾰκᾰ~- like ποιεω";
    stem imperfect: "~εκᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ᾰκᾰ~- like χρημᾰτῐζω";
    stem pass_: "~ᾰκεκ~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~εκᾰ~εσ- like εὐλογεω";
    stem aorist_subj_act_1_sg: "~ᾰκᾰ~εσ- like ποιεω";
    stem pass: "~ᾰκ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰκεκ~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ᾰκεκ~η- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ᾰκεκ~ησ- like ἐλπω";
    stem pluperfect_act: "~εκεκ~ηκ- like πᾰρᾰκᾰλεω";
    stem pluperfect: "~εκεκ~η- like ἀνῐστημῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~εκ~ηθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Παιδεραστεω: 3 words (κρατεω, παιδεραστεω, στατεω). Like Εὐλαβεομαι, except in 38 cells: perfect_ind_act_3 sg, perfect_ind_act_3 pl, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, ….
    conjugation!("παιδεραστεω", 3, "~α~εω", like Εὐλαβεομαι;
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰ~η- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ᾰ~ησ- like βουλευω";
    stem pluperfect_act: "~ᾰ~ηκειν- like ποιεω";
    stem pluperfect: "~ᾰ~η- like ποιεω";
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Σταθμαω: 3 words (χαλαω, καθοραω, σταθμαω). Like Παιδεραστεω, except in 81 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("σταθμαω", 3, "~α~αω", like Παιδεραστεω;
    stem lemma: "~ᾰ~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass_: "~ᾰ~ησθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ησθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass: "~ᾰ~ησθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~η- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~ᾰ~ησ- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Θῡμῐαω: 3 words (ἐαω, θῡμῐαω, φωραω). Like Πειρᾰω, except in 45 cells: future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, future_ind_mid_2 sg, ….
    conjugation!("θῡμῐαω", 3, "~αω", like Πειρᾰω;
    stem pass_: "~ᾱθησ- like ποιεω";
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_2: "~ᾱσῃ|~ᾱσει", _, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, _, "%ε~ᾱμένοι ὦσῐ|%ε~ᾱμένοι ὦσῐν";
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_perf: derived, derived, _;
    participle_perf: _, _, derived;
    ),
    // Λεγομαι: 3 words (φθεγγομαι, ἐρευγομαι, λεγομαι). Like Δρᾰσσομαι, except in 76 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("λεγομαι", 3, "~γομαι", like Δρᾰσσομαι;
    stem imperfect: "~γ- like βουλομαι";
    stem future_ind_act_1_sg: "~ξ- like ἑπομαι";
    stem pass_: "~χθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~γητον- like ποιεω";
    stem pass: "~γ- like ἀειρω";
    ind_act_1: "~γομαι", _, _;
    ind_mid_1: "~γομαι", _, "~γομεθᾰ";
    ind_mid_2: "~γῃ|~γει", "~γεσθον", _;
    ind_pass_2: _, _, "~γεσθε";
    ind_pass_3: "~γεται", _, "~γονται";
    subj_mid_1: "~γωμαι", _, _;
    subj_mid_2: "~γῃ", "~γησθον", _;
    subj_pass_1: _, _, "~γωμεθᾰ";
    subj_pass_2: "~γῃ", _, "~γησθε";
    subj_pass_3: "~γηται", _, "~γωνται";
    opt_mid_1: "~γοιμην", _, "~γοιμεθᾰ";
    opt_mid_2: "~γοιο", _, "~γοισθε";
    opt_mid_3: "~γοιτο", "~γοισθην", "~γοιντο";
    opt_pass_2: _, "~γοισθον", _;
    present_imperative_mid_2: "~γου", _, "~γεσθε";
    present_imperative_mid_3: _, _, "~γεσθων";
    present_imperative_pass_2: _, _, "~γεσθε";
    present_imperative_pass_3: "~γεσθω", "~γεσθων", "~γεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἐι~γμαι", _, _;
    perfect_ind_mid_2: "ἐι~ξαι", "ἐι~χθον", _;
    perfect_ind_mid_3: "ἐι~κται", _, "ἐι~γᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_mid_1: _, _, "ἐι~γμένοι ὦμεν";
    perfect_subj_mid_2: "ἐι~γμένος ᾖς", "ἐι~γμένω ἦτον", "ἐι~γμένοι ἦτε";
    perfect_subj_mid_3: "ἐι~γμένος ᾖ", _, "ἐι~γμένοι ὦσῐ";
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_mid_1: "ἐι~γμένος εἴην", _, "ἐι~γμένοι εἴημεν";
    perfect_opt_mid_2: "ἐι~γμένος εἴης", "ἐι~γμένω εἴητον", "ἐι~γμένοι εἴητε";
    perfect_opt_mid_3: "ἐι~γμένος εἴη", "ἐι~γμένω εἰήτην", "ἐι~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐι~ξο", _, "ἐι~χθε";
    perfect_imperative_mid_3: _, _, "ἐι~χθων";
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_mid_1: _, _, "ἐι~γμεθᾰ";
    pluperfect_mid_2: "ἐι~ξο", "ἐι~χθον", _;
    pluperfect_mid_3: "ἐι~κτο", _, "ἐι~γᾰτο";
    infinitive_pres: _, _, "~γεσθαι";
    infinitive_perf: _, derived, _;
    participle_pres: _, _, "~γομενος";
    participle_perf: _, _, derived;
    ),
    // Λλᾰμβᾰνω: 3 words (ξῠλλᾰμβᾰνω, προκᾰτᾰλᾰμβᾰνω, λλᾰμβᾰνω). Like Πῠρσαινω, except in 61 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λλᾰμβᾰνω", 3, "~λᾰμβᾰνω", like Πῠρσαινω;
    stem lemma: "~λᾰμβᾰν- like βᾰπτῐζω";
    stem imperfect: "~ᾰμβᾰν- like ἐχω";
    stem future_ind_act_1_sg: "~ληψ- like ἑπομαι";
    stem pass_: "~ληφθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰβ- like προκᾰτᾰλᾰμβᾰνω";
    stem aorist_ind_pass_1_sg: "~ηφθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~λᾰβ- like ἀναιρεω";
    stem pass: "~ληφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηφ- like προκᾰτᾰλᾰμβᾰνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἐι~ημμαι", _, _;
    perfect_ind_mid_2: "ἐι~ηψαι", "ἐι~ηφθον", _;
    perfect_ind_mid_3: "ἐι~ηπται", _, "ἐι~ηφᾰται";
    perfect_ind_pass_1: _, _, "ἐι~ημμεθᾰ";
    perfect_ind_pass_2: _, _, "ἐι~ηφθε";
    perfect_subj_mid_1: _, _, "ἐι~ημμένοι ὦμεν";
    perfect_subj_mid_2: "ἐι~ημμένος ᾖς", "ἐι~ημμένω ἦτον", "ἐι~ημμένοι ἦτε";
    perfect_subj_mid_3: "ἐι~ημμένος ᾖ", _, "ἐι~ημμένοι ὦσῐ";
    perfect_subj_pass_1: "ἐι~ημμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐι~ημμένος εἴην", _, "ἐι~ημμένοι εἴημεν";
    perfect_opt_mid_2: "ἐι~ημμένος εἴης", "ἐι~ημμένω εἴητον", "ἐι~ημμένοι εἴητε";
    perfect_opt_mid_3: "ἐι~ημμένος εἴη", "ἐι~ημμένω εἰήτην", "ἐι~ημμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐι~ηψο", _, "ἐι~ηφθε";
    perfect_imperative_mid_3: _, _, "ἐι~ηφθων";
    perfect_imperative_pass_2: _, _, "ἐι~ηφθε";
    perfect_imperative_pass_3: "ἐι~ηφθω", "ἐι~ηφθων", "ἐι~ηφθων";
    infinitive_perf: _, "ἐι~ηφθαι", _;
    participle_perf: _, _, "ἐι~ημμενος";
    ),
    // Ερεω: 3 words (εργεω, ερεω, ετεω). Like Εἰμῐ, except in 62 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ερεω", 3, "ε~εω", like Εἰμῐ;
    stem future_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    ind_act_1: "ἐ~ω", _, "ἐ~ουμεν";
    ind_act_2: "ἐ~εις", "ἐ~ειτον", _;
    ind_act_3: "ἐ~ει", _, "ἐ~ουσῐ|ἐ~ουσῐν";
    ind_mid_1: "ἐ~ουμαι", _, "ἐ~ουμεθᾰ";
    ind_mid_2: "ἐ~ει|ἐ~ῃ", _, _;
    ind_mid_3: _, "ἐ~εισθον", _;
    ind_pass_2: _, "ἐ~εισθον", "ἐ~εισθε";
    ind_pass_3: "ἐ~ειται", "ἐ~εισθον", "ἐ~ουνται";
    subj_act_1: _, _, "ἐ~ωμεν";
    subj_act_2: "ἐ~ῃς", _, _;
    subj_act_3: "ἐ~ῃ", "ἐ~ητον", "ἐ~ωσῐ|ἐ~ωσῐν";
    subj_mid_1: "ἐ~ωμαι", _, _;
    subj_mid_2: _, "ἐ~ησθον", _;
    subj_pass_1: _, _, "ἐ~ωμεθᾰ";
    subj_pass_2: _, _, "ἐ~ησθε";
    subj_pass_3: "ἐ~ηται", _, "ἐ~ωνται";
    opt_act_1: "ἐ~οιην|ἐ~οιμῐ", _, "ἐ~οιμεν|ἐ~οιημεν";
    opt_act_2: "ἐ~οιης|ἐ~οις", "ἐ~οιτον|ἐ~οιητον", "ἐ~οιτε|ἐ~οιητε";
    opt_act_3: "ἐ~οιη|ἐ~οι", "ἐ~οιτην|ἐ~οιητην", "ἐ~οιεν|ἐ~οιησᾰν";
    opt_mid_1: "ἐ~οιμην", _, "ἐ~οιμεθᾰ";
    opt_mid_2: "ἐ~οιο", _, "ἐ~οισθε";
    opt_mid_3: "ἐ~οιτο", "ἐ~οισθην", "ἐ~οιντο";
    opt_pass_2: _, "ἐ~οισθον", _;
    present_imperative_act_2: "ἐ~ει", _, "ἐ~ειτε";
    present_imperative_act_3: _, _, "ἐ~ουντων";
    present_imperative_mid_2: "ἐ~ου", "ἐ~εισθον", "ἐ~εισθε";
    present_imperative_mid_3: _, _, "ἐ~εισθων";
    present_imperative_pass_2: _, "ἐ~εισθον", "ἐ~εισθε";
    present_imperative_pass_3: "ἐ~εισθω", "ἐ~εισθων", "ἐ~εισθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    infinitive_pres: "ἐ~ειν", _, "ἐ~εισθαι";
    participle_pres: "ἐ~ων", _, "ἐ~ουμενος";
    ),
    // Θρεομαι: 3 words (ὠνεομαι, θρεομαι, λογεομαι). Like Δηλεομαι, except in 56 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, ind_pass_2 du, ind_pass_3 du, ….
    conjugation!("θρεομαι", 3, "~εομαι", like Δηλεομαι;
    stem lemma: "~ε- like βουλομαι";
    stem imperfect: "~ε- like βουλομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ὠνεομαι";
    stem pass: "~ηθ- like ὠνεομαι";
    stem perfect_ind_mid_1_sg: "~η- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ησ- like ποιεω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Κηρῡσσω: 3 words (πῠρεσσω, κηρῡσσω, ἀλλᾰσσω). Like Τᾰσσω, except in 9 cells: imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("κηρῡσσω", 3, "~σσω", like Τᾰσσω;
    stem imperfect: "~σσ- like βουλευω";
    stem perfect_ind_act_1_sg: "~χ- like ποιεω";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, _, "%ε~χᾰται";
    perfect_subj_mid_3: _, _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    pluperfect_mid_3: _, _, "ἐ%ε~χᾰτο";
    ),
    // Φᾰρμᾰσσω: 2 words (τᾰρᾰσσω, θωρησσω). Like Τᾰσσω, except in 47 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("φᾰρμᾰσσω", 2, "~σσω", like Τᾰσσω;
    stem lemma: "~σσ- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like προκᾰτᾰλᾰμβᾰνω";
    stem aorist_subj_act_1_sg: "~ξ- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~χᾰται";
    pluperfect_mid_3: _, _, "ἐ%ε~χᾰτο";
    future_perfect_ind_mid_1: "%ε~ξομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~ξεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ξομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ξῃ", "%ε~ξεσθον", "%ε~ξεσθε";
    future_perfect_ind_pass_3: "%ε~ξεται", "%ε~ξεσθον", "%ε~ξονται";
    future_perfect_opt_pass_1: "%ε~ξοιμην", _, "%ε~ξοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~ξοιο", "%ε~ξοισθον", "%ε~ξοισθε";
    future_perfect_opt_pass_3: "%ε~ξοιτο", "%ε~ξοισθην", "%ε~ξοιντο";
    infinitive_futp: _, _, "%ε~ξεσθαι";
    participle_futp: _, _, "%ε~ξομενος";
    ),
    // Πλᾰναω: 2 words (δαμναω, πλᾰναω). Like Πῠρσαινω, except in 99 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("πλᾰναω", 2, "~ναω", like Πῠρσαινω;
    stem imperfect: "~ν- like φοιτᾰω";
    stem future_ind_act_1_sg: "~γησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~νησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~νηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~νησ- like ἐχω";
    stem pass: "~νηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~νηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~νη- like ἐχω";
    stem perfect_ind_mid_2_sg: "~νησ- like ποιεω";
    stem pluperfect_act: "~νηκειν- like ποιεω";
    stem pluperfect: "~νη- like ποιεω";
    ind_act_1: "~νω", _, "~νωμεν";
    ind_act_2: "~νᾳς", "~νᾱτον", _;
    ind_act_3: "~νᾳ", _, "~νωσῐ";
    ind_mid_1: "~νωμαι", _, "~νωμεθᾰ";
    ind_mid_2: "~νᾳ", _, _;
    ind_mid_3: _, "~νᾱσθον", _;
    ind_pass_2: _, "~νᾱσθον", "~νᾱσθε";
    ind_pass_3: "~νᾱται", "~νᾱσθον", "~νωνται";
    subj_act_1: _, _, "~νωμεν";
    subj_act_2: "~νᾳς", _, _;
    subj_act_3: "~νᾳ", "~νᾱτον", "~νωσῐ";
    subj_mid_1: "~νωμαι", _, _;
    subj_mid_2: _, "~νᾱσθον", _;
    subj_pass_1: _, _, "~νωμεθᾰ";
    subj_pass_2: _, _, "~νᾱσθε";
    subj_pass_3: "~νᾱται", _, "~νωνται";
    opt_act_1: "~νῳην", _, "~νῳμεν";
    opt_act_2: "~νῳης", "~νῳτον", _;
    opt_act_3: "~νῳη", "~νῳτην", _;
    opt_mid_1: "~νῳμην", _, "~νῳμεθᾰ";
    opt_mid_2: "~νῳο", _, "~νῳσθε";
    opt_mid_3: "~νῳτο", "~νῳσθην", "~νῳντο";
    opt_pass_2: _, "~νῳσθον", _;
    present_imperative_act_2: "~νᾱ", _, "~νᾱτε";
    present_imperative_act_3: _, _, "~νωντων";
    present_imperative_mid_2: "~νω", "~νᾱσθον", "~νᾱσθε";
    present_imperative_mid_3: _, _, "~νᾱσθων";
    present_imperative_pass_2: _, "~νᾱσθον", "~νᾱσθε";
    present_imperative_pass_3: "~νᾱσθω", "~νᾱσθων", "~νᾱσθων";
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_pres: "~νᾱν", _, "~νᾱσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "~νων", _, "~νωμενος";
    ),
    // Ἰαινω: 2 words (σαιρω, ἐναιρω). Like Κορινθιαζομαι, except in 36 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, ….
    conjugation!("ἰαινω", 2, "~αι~ω", like Κορινθιαζομαι;
    stem lemma: "~αι~- like βουλευω";
    stem imperfect: "~αι~- like ἰαινω";
    stem aorist_ind_act_1_sg: "~η~- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~α~θη- like ἰαινω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~α~θ- like ἰαινω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, derived;
    imperfect_pass_3: derived, derived, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: _, derived, derived;
    ),
    // Ἐφᾰγον: 2 words (ἐφᾰγον, ἐπορον). Like Εἰμῐ, except in 26 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, ….
    conjugation!("ἐφᾰγον", 2, "ἐ~ον", like Εἰμῐ;
    ind_act_1: "ἐ~ον", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    aorist_ind_act_1: "ἐ~ον", _, "ἐ~ομεν";
    aorist_ind_act_2: _, _, "ἐ~ετε";
    aorist_ind_act_3: "ἐ~ε", _, "ἐ~ον";
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: "~ῃς", "~ητον", _;
    aorist_subj_act_3: "~ῃ", _, _;
    aorist_opt_act_1: "~οιμῐ", _, "~οιμεν";
    aorist_opt_act_2: "~οις", "~οιτον", "~οιτε";
    aorist_opt_act_3: "~οι", "~οιτην", "~οιεν";
    aorist_imperative_act_2: "~ε", "~ετον", _;
    aorist_imperative_act_3: _, _, "~οντων";
    infinitive_aor: "~ειν", _, _;
    participle_aor: "~ων", _, _;
    ),
    // Εἰδον: 2 words (εἰπον, εἰδον). Like Ἐφᾰγον, except in 6 cells: ind_act_1 sg, future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du.
    conjugation!("εἰδον", 2, "ε~ον", like Ἐφᾰγον;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like εἰδον";
    stem aorist_subj_act_1_sg: "~- like ἀναιρεω";
    ind_act_1: "ε~ον", _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Πτᾰρνῠμαι: 2 words (πτᾰρνῠμαι, καινῠμαι). Like Ἐφᾰγον, except in 33 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("πτᾰρνῠμαι", 2, "~νῠμαι", like Ἐφᾰγον;
    ind_act_1: "~νῠμαι", _, _;
    ind_mid_1: "~νῠμαι", _, "~νῠμεθᾰ";
    ind_mid_2: "~νῠσαι", "~νῠσθον", _;
    ind_pass_2: _, _, "~νῠσθε";
    ind_pass_3: "~νῠται", _, "~νῠνται";
    subj_mid_1: "~νῠωμαι", _, _;
    subj_mid_2: "~νῠῃ", "~νῠησθον", _;
    subj_pass_1: _, _, "~νῠωμεθᾰ";
    subj_pass_2: "~νῠῃ", _, "~νῠησθε";
    subj_pass_3: "~νῠηται", _, "~νῠωνται";
    opt_mid_1: "~νῠοιμην", _, "~νῠοιμεθᾰ";
    opt_mid_2: "~νῠοιο", _, "~νῠοισθε";
    opt_mid_3: "~νῠοιτο", "~νῠοισθην", "~νῠοιντο";
    opt_pass_2: _, "~νῠοισθον", _;
    present_imperative_mid_2: "~νῠσο", _, "~νῠσθε";
    present_imperative_mid_3: _, _, "~νῠσθων";
    present_imperative_pass_2: _, _, "~νῠσθε";
    present_imperative_pass_3: "~νῠσθω", "~νῠσθων", "~νῠσθων";
    infinitive_pres: _, _, "~νῠσθαι";
    participle_pres: _, _, "~νῠμενος";
    ),
    // Λαλαγεω: 2 words (καναχεω, λαλαγεω). Like Προσκᾰλεω, except in 79 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λαλαγεω", 2, "~α~α~εω", like Προσκᾰλεω;
    stem lemma: "~ᾰ~ᾰ~- like ποιεω";
    stem imperfect: "~ᾰ~ᾰ~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ᾰ~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ᾰ~ηθ- like ἐχω";
    stem pass: "~ᾰ~ᾰ~ηθ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, derived;
    perfect_imperative_act_3: derived, derived, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_perf: derived, derived, _;
    participle_perf: _, _, derived;
    ),
    // Μετᾰκᾰλεω: 2 words (μηχᾰνορρᾰφεω, μετᾰκᾰλεω). Like Προσκᾰλεω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("μετᾰκᾰλεω", 2, "~ᾰ~ᾰ~εω", like Προσκᾰλεω;
    stem lemma: "~α~α~- like ποιεω";
    stem imperfect: "~ε~α~- like εὐλογεω";
    stem future_ind_act_1_sg: "~α~α~εσ- like ἐχω";
    stem pass_: "~α~α~εθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~α~εσ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~α~α~εσ- like ἐχω";
    stem pass: "~α~α~εθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~α~εκα~εκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~α~εκα~ε- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~α~εκα~εσ- like ἐλπω";
    stem pluperfect: "~ε~εκα~ε- like ἀνῐστημῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~ε~α~εθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ε~εκα~εκειν", _, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Αρχομαι: 2 words (αλθαινομαι, αρχομαι). Like Εἰμῐ, except in 58 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("αρχομαι", 2, "α~ομαι", like Εἰμῐ;
    ind_act_1: "ἀ~ω", _, "ἀ~ομεν";
    ind_act_2: "ἀ~εις", "ἀ~ετον", _;
    ind_act_3: "ἀ~ει", _, "ἀ~ουσῐ";
    ind_mid_1: "ἀ~ομαι", _, "ἀ~ομεθᾰ";
    ind_mid_2: "ἀ~ῃ", _, _;
    ind_mid_3: _, "ἀ~εσθον", _;
    ind_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    ind_pass_3: "ἀ~εται", "ἀ~εσθον", "ἀ~ονται";
    subj_act_1: _, _, "ἀ~ωμεν";
    subj_act_2: "ἀ~ῃς", _, _;
    subj_act_3: "ἀ~ῃ", "ἀ~ητον", "ἀ~ωσῐ";
    subj_mid_1: "ἀ~ωμαι", _, _;
    subj_mid_2: _, "ἀ~ησθον", _;
    subj_pass_1: _, _, "ἀ~ωμεθᾰ";
    subj_pass_2: _, _, "ἀ~ησθε";
    subj_pass_3: "ἀ~ηται", _, "ἀ~ωνται";
    opt_act_1: "ἀ~οιμῐ", _, "ἀ~οιμεν";
    opt_act_2: "ἀ~οις", "ἀ~οιτον", _;
    opt_act_3: "ἀ~οι", "ἀ~οιτην", _;
    opt_mid_1: "ἀ~οιμην", _, "ἀ~οιμεθᾰ";
    opt_mid_2: "ἀ~οιο", _, "ἀ~οισθε";
    opt_mid_3: "ἀ~οιτο", "ἀ~οισθην", "ἀ~οιντο";
    opt_pass_2: _, "ἀ~οισθον", _;
    present_imperative_act_2: "ἀ~ε", _, "ἀ~ετε";
    present_imperative_act_3: _, _, "ἀ~οντων";
    present_imperative_mid_2: "ἀ~ου", "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_mid_3: _, _, "ἀ~εσθων";
    present_imperative_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_pass_3: "ἀ~εσθω", "ἀ~εσθων", "ἀ~εσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    infinitive_pres: "ἀ~ειν", _, "ἀ~εσθαι";
    participle_pres: "ἀ~ων", _, "ἀ~ομενος";
    ),
    // Στερεω: 1 word (στερεω). Like Σκοπεω, except in 58 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_act_3 du, aorist_subj_act_3 pl, aorist_subj_mid_2 sg, ….
    conjugation!("στερεω", 1, "~εω", like Σκοπεω;
    stem future_ind_act_1_sg: "~- like φαινω";
    stem pass_: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~η- like σβεννῡμῐ";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_1: "ἐ~ηκειν", _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    future_perfect_ind_mid_1: "ἐ~ησομαι", _, _;
    future_perfect_ind_mid_3: _, "ἐ~ησεσθον", _;
    future_perfect_ind_pass_1: _, _, "ἐ~ησομεθᾰ";
    future_perfect_ind_pass_2: "ἐ~ησῃ", "ἐ~ησεσθον", "ἐ~ησεσθε";
    future_perfect_ind_pass_3: "ἐ~ησεται", "ἐ~ησεσθον", "ἐ~ησονται";
    future_perfect_opt_pass_1: "ἐ~ησοιμην", _, "ἐ~ησοιμεθᾰ";
    future_perfect_opt_pass_2: "ἐ~ησοιο", "ἐ~ησοισθον", "ἐ~ησοισθε";
    future_perfect_opt_pass_3: "ἐ~ησοιτο", "ἐ~ησοισθην", "ἐ~ησοιντο";
    infinitive_futp: _, _, "ἐ~ησεσθαι";
    participle_futp: _, _, "ἐ~ησομενος";
    ),
    // Ὀτρῡνω: 1 word (ὀτρῡνω). Like Πῠρσαινω, except in 68 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ὀτρῡνω", 1, "ὀ~ω", like Πῠρσαινω;
    ind_act_1: "ὀ~ω", _, "ὀ~ομεν";
    ind_act_2: "ὀ~εις", "ὀ~ετον", _;
    ind_act_3: "ὀ~ει", _, "ὀ~ουσῐ|ὀ~ουσῐν";
    ind_mid_1: "ὀ~ομαι", _, "ὀ~ομεθᾰ";
    ind_mid_2: "ὀ~ῃ|ὀ~ει", _, _;
    ind_mid_3: _, "ὀ~εσθον", _;
    ind_pass_2: _, "ὀ~εσθον", "ὀ~εσθε";
    ind_pass_3: "ὀ~εται", "ὀ~εσθον", "ὀ~ονται";
    subj_act_1: _, _, "ὀ~ωμεν";
    subj_act_2: "ὀ~ῃς", _, _;
    subj_act_3: "ὀ~ῃ", "ὀ~ητον", "ὀ~ωσῐ|ὀ~ωσῐν";
    subj_mid_1: "ὀ~ωμαι", _, _;
    subj_mid_2: _, "ὀ~ησθον", _;
    subj_pass_1: _, _, "ὀ~ωμεθᾰ";
    subj_pass_2: _, _, "ὀ~ησθε";
    subj_pass_3: "ὀ~ηται", _, "ὀ~ωνται";
    opt_act_1: "ὀ~οιμῐ", _, "ὀ~οιμεν";
    opt_act_2: "ὀ~οις", "ὀ~οιτον", _;
    opt_act_3: "ὀ~οι", "ὀ~οιτην", _;
    opt_mid_1: "ὀ~οιμην", _, "ὀ~οιμεθᾰ";
    opt_mid_2: "ὀ~οιο", _, "ὀ~οισθε";
    opt_mid_3: "ὀ~οιτο", "ὀ~οισθην", "ὀ~οιντο";
    opt_pass_2: _, "ὀ~οισθον", _;
    present_imperative_act_2: "ὀ~ε", _, "ὀ~ετε";
    present_imperative_act_3: _, _, "ὀ~οντων";
    present_imperative_mid_2: "ὀ~ου", "ὀ~εσθον", "ὀ~εσθε";
    present_imperative_mid_3: _, _, "ὀ~εσθων";
    present_imperative_pass_2: _, "ὀ~εσθον", "ὀ~εσθε";
    present_imperative_pass_3: "ὀ~εσθω", "ὀ~εσθων", "ὀ~εσθων";
    imperfect_act_1: "ὠ~ον", _, _;
    imperfect_act_2: "ὠ~ες", _, "ὠ~ετε";
    imperfect_act_3: "ὠ~ε|ὠ~εν", _, _;
    imperfect_mid_1: "ὠ~ομην", _, "ὠ~ομεθᾰ";
    imperfect_mid_2: "ὠ~ου", _, _;
    imperfect_mid_3: "ὠ~ετο", _, "ὠ~οντο";
    imperfect_pass_2: _, "ὠ~εσθον", "ὠ~εσθε";
    imperfect_pass_3: _, "ὠ~εσθην", _;
    infinitive_pres: "ὀ~ειν", _, "ὀ~εσθαι";
    participle_pres: "ὀ~ων", _, "ὀ~ομενος";
    ),
    // Γυμνοω: 1 word (κυκλοω). Like Ποιμαινω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("γυμνοω", 1, "~υ~οω", like Ποιμαινω;
    stem lemma: "~ῠ~- like γῡροω";
    stem imperfect: "~ῠ~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass_: "~ῠ~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass: "~ῠ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκῠ~ωκ- like ἀνῐστημῐ";
    stem perfect_ind_mid_1_sg: "~εκῠ~ω- like ἀνῐστημῐ";
    stem perfect_ind_mid_2_sg: "~εκῠ~ωσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Αισχυντεω: 1 word (αισχυντεω). Like Αρχομαι, except in 82 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("αισχυντεω", 1, "α~εω", like Αρχομαι;
    stem lemma: "~- like ἀρῐθμεω";
    stem future_ind_act_1_sg: "~ησ- like ἀρῐθμεω";
    stem pass_: "~ηθησ- like ἀρῐθμεω";
    stem aorist_ind_act_1_sg: "~ησ- like αισχυντεω";
    stem aorist_ind_pass_1_sg: "~ηθη- like αισχυντεω";
    stem aorist_subj_act_1_sg: "~ησ- like αισχυντεω";
    stem pass: "~ηθ- like αισχυντεω";
    stem perfect_ind_act_1_sg: "~ηκ- like αισχυντεω";
    stem pluperfect_act: "~ηκε- like αισχυντεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: "η~ουν", _, "η~ουμεν";
    imperfect_act_2: "η~εις", "η~ειτον", "η~ειτε";
    imperfect_act_3: "η~ει", "η~ειτην", _;
    imperfect_mid_1: "η~ουμην", _, "η~ουμεθᾰ";
    imperfect_mid_2: "η~ου", "η~εισθον", "η~εισθε";
    imperfect_mid_3: "η~ειτο", "η~εισθην", "η~ουντο";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: _, derived, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "η~ημαι", _, "η~ημεθᾰ";
    perfect_ind_mid_2: "η~ησαι", "η~ησθον", "η~ησθε";
    perfect_ind_mid_3: "η~ηται", _, "η~ηνται";
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_1: "η~ημένος ὦ", _, "η~ημένοι ὦμεν";
    perfect_subj_mid_2: "η~ημένος ᾖς", "η~ημένω ἦτον", "η~ημένοι ἦτε";
    perfect_subj_mid_3: "η~ημένος ᾖ", _, "η~ημένοι ὦσῐ";
    perfect_opt_mid_1: "η~ημένος εἴην", _, "η~ημένοι εἴημεν";
    perfect_opt_mid_2: "η~ημένος εἴης", "η~ημένω εἴητον", "η~ημένοι εἴητε";
    perfect_opt_mid_3: "η~ημένος εἴη", "η~ημένω εἰήτην", "η~ημένοι εἴησᾰν";
    perfect_imperative_act_2: derived, _, _;
    perfect_imperative_mid_2: "η~ησο", _, _;
    perfect_imperative_mid_3: "η~ησθω", "η~ησθων", _;
    pluperfect_mid_1: "η~ημην", _, "η~ημεθᾰ";
    pluperfect_mid_2: "η~ησο", "η~ησθον", "η~ησθε";
    pluperfect_mid_3: "η~ητο", "η~ησθην", "η~ηντο";
    infinitive_perf: _, "η~ησθαι", _;
    participle_perf: _, "η~ημενος", _;
    ),
    // Αἰσθᾰνομαι: 1 word (αἰσθᾰνομαι). Like Μᾰρνᾰμαι, except in 133 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("αἰσθᾰνομαι", 1, "αἰ~ᾰνομαι", like Μᾰρνᾰμαι;
    stem pass: "~ηθ- like αἰσθᾰνομαι";
    ind_act_1: "αἰ~ᾰνομαι", _, _;
    ind_mid_1: "αἰ~ανομαι", _, "αἰ~ανομεθᾰ";
    ind_mid_2: "αἰ~ανῃ|αἰ~ανει", "αἰ~ανεσθον", _;
    ind_pass_2: _, _, "αἰ~ανεσθε";
    ind_pass_3: "αἰ~ανεται", _, "αἰ~ανονται";
    subj_mid_1: "αἰ~ανωμαι", _, _;
    subj_mid_2: "αἰ~ανῃ", "αἰ~ανησθον", _;
    subj_pass_1: _, _, "αἰ~ανωμεθᾰ";
    subj_pass_2: "αἰ~ανῃ", _, "αἰ~ανησθε";
    subj_pass_3: "αἰ~ανηται", _, "αἰ~ανωνται";
    opt_mid_1: "αἰ~ανοιμην", _, "αἰ~ανοιμεθᾰ";
    opt_mid_2: "αἰ~ανοιο", _, "αἰ~ανοισθε";
    opt_mid_3: "αἰ~ανοιτο", "αἰ~ανοισθην", "αἰ~ανοιντο";
    opt_pass_2: _, "αἰ~ανοισθον", _;
    present_imperative_mid_2: "αἰ~ανου", _, "αἰ~ανεσθε";
    present_imperative_mid_3: _, _, "αἰ~ανεσθων";
    present_imperative_pass_2: _, _, "αἰ~ανεσθε";
    present_imperative_pass_3: "αἰ~ανεσθω", "αἰ~ανεσθων", "αἰ~ανεσθων";
    imperfect_mid_1: "ᾐ~ανομην", _, "ᾐ~ανομεθᾰ";
    imperfect_mid_2: "ᾐ~ανου", "ᾐ~ανεσθον", _;
    imperfect_mid_3: "ᾐ~ανετο", _, "ᾐ~ανοντο";
    imperfect_pass_2: _, _, "ᾐ~ανεσθε";
    imperfect_pass_3: _, "ᾐ~ανεσθην", _;
    future_ind_mid_1: "αἰ~ησομαι", _, _;
    future_ind_mid_2: "αἰ~ησῃ|αἰ~ησει", "αἰ~ησεσθον", _;
    future_ind_pass_1: "αἰ~ηθησομαι|αἰ~ανθησομαι", _, "αἰ~ηθησομεθᾰ|αἰ~ανθησομεθᾰ";
    future_ind_pass_2: "αἰ~ηθησῃ|αἰ~ηθησει|αἰ~ανθησῃ|αἰ~ανθησει", "αἰ~ηθησεσθον|αἰ~ανθησεσθον", "αἰ~ηθησεσθε|αἰ~ανθησεσθε";
    future_ind_pass_3: "αἰ~ηθησεται|αἰ~ανθησεται", _, "αἰ~ηθησονται|αἰ~ανθησονται";
    future_opt_mid_1: "αἰ~ησοιμην", _, "αἰ~ησοιμεθᾰ";
    future_opt_pass_1: "αἰ~ηθησοιμην|αἰ~ανθησοιμην", _, "αἰ~ηθησοιμεθᾰ|αἰ~ανθησοιμεθᾰ";
    future_opt_pass_2: "αἰ~ηθησοιο|αἰ~ανθησοιο", "αἰ~ηθησοισθον|αἰ~ανθησοισθον", "αἰ~ηθησοισθε|αἰ~ανθησοισθε";
    future_opt_pass_3: "αἰ~ηθησοιτο|αἰ~ανθησοιτο", "αἰ~ηθησοισθην|αἰ~ανθησοισθην", "αἰ~ηθησοιντο|αἰ~ανθησοιντο";
    aorist_ind_mid_1: "ᾐ~ομην|ᾐ~ησᾰμην", _, "ᾐ~ομεθᾰ|ᾐ~ησᾰμεθᾰ";
    aorist_ind_mid_2: "ᾐ~ου|ᾐ~ησω", "ᾐ~εσθον|ᾐ~ησᾰσθον", "ᾐ~εσθε|ᾐ~ησᾰσθε";
    aorist_ind_mid_3: "ᾐ~ετο|ᾐ~ησᾰτο", "ᾐ~εσθην|ᾐ~ησᾰσθην", "ᾐ~οντο|ᾐ~ησᾰντο";
    aorist_ind_pass_2: _, "ᾐ~ηθητον", _;
    aorist_subj_mid_1: "αἰ~ωμαι|αἰ~ησωμαι", _, "αἰ~ωμεθᾰ|αἰ~ησωμεθᾰ";
    aorist_subj_mid_2: "αἰ~ῃ|αἰ~ησῃ", "αἰ~ησθον|αἰ~ησησθον", "αἰ~ησθε|αἰ~ησησθε";
    aorist_subj_mid_3: "αἰ~ηται|αἰ~ησηται", _, "αἰ~ωνται|αἰ~ησωνται";
    aorist_opt_mid_1: "αἰ~οιμην|αἰ~ησαιμην", _, "αἰ~οιμεθᾰ|αἰ~ησαιμεθᾰ";
    aorist_opt_mid_2: "αἰ~οιο|αἰ~ησαιο", "αἰ~οισθον|αἰ~ησαισθον", "αἰ~οισθε|αἰ~ησαισθε";
    aorist_opt_mid_3: "αἰ~οιτο|αἰ~ησαιτο", "αἰ~οισθην|αἰ~ησαισθην", "αἰ~οιντο|αἰ~ησαιντο";
    aorist_imperative_mid_2: "αἰ~ου|αἰ~ησαι", "αἰ~εσθον|αἰ~ησᾰσθον", "αἰ~εσθε|αἰ~ησᾰσθε";
    aorist_imperative_mid_3: "αἰ~εσθω|αἰ~ησᾰσθω", "αἰ~εσθων|αἰ~ησᾰσθων", _;
    perfect_ind_mid_1: "ᾐ~ημαι", _, _;
    perfect_ind_mid_2: "ᾐ~ησαι", "ᾐ~ησθον", _;
    perfect_ind_mid_3: "ᾐ~ηται", _, "ᾐ~ηνται";
    perfect_ind_pass_1: _, _, "ᾐ~ημεθᾰ";
    perfect_ind_pass_2: _, _, "ᾐ~ησθε";
    perfect_subj_mid_1: _, _, "ᾐ~ημένοι ὦμεν";
    perfect_subj_mid_2: "ᾐ~ημένος ᾖς", "ᾐ~ημένω ἦτον", "ᾐ~ημένοι ἦτε";
    perfect_subj_mid_3: "ᾐ~ημένος ᾖ", _, "ᾐ~ημένοι ὦσῐ|ᾐ~ημένοι ὦσῐν";
    perfect_subj_pass_1: "ᾐ~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ᾐ~ημένος εἴην", _, "ᾐ~ημένοι εἴημεν";
    perfect_opt_mid_2: "ᾐ~ημένος εἴης", "ᾐ~ημένω εἴητον", "ᾐ~ημένοι εἴητε";
    perfect_opt_mid_3: "ᾐ~ημένος εἴη", "ᾐ~ημένω εἰήτην", "ᾐ~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: "ᾐ~ησο", _, "ᾐ~ησθε";
    perfect_imperative_mid_3: _, _, "ᾐ~ησθων";
    perfect_imperative_pass_2: _, _, "ᾐ~ησθε";
    perfect_imperative_pass_3: "ᾐ~ησθω", "ᾐ~ησθων", "ᾐ~ησθων";
    pluperfect_mid_1: _, _, "ᾐ~ημεθᾰ";
    pluperfect_mid_2: "ᾐ~ησο", "ᾐ~ησθον", _;
    pluperfect_mid_3: "ᾐ~ητο", _, "ᾐ~ηντο";
    pluperfect_pass_1: "ᾐ~ημην", _, _;
    pluperfect_pass_2: _, _, "ᾐ~ησθε";
    pluperfect_pass_3: _, "ᾐ~ησθην", _;
    infinitive_pres: _, _, "αἰ~ανεσθαι";
    infinitive_fut: _, _, "αἰ~ηθησεσθαι|αἰ~ανθησεσθαι";
    infinitive_aor: _, "αἰ~εσθαι|αἰ~ησᾰσθαι", _;
    infinitive_perf: _, "ᾐ~ησθαι", _;
    participle_pres: _, _, "αἰ~ανομενος";
    participle_fut: _, _, "αἰ~ηθησομενος|αἰ~ανθησομενος";
    participle_aor: _, "αἰ~ομενος|αἰ~ησᾰμενος", _;
    participle_perf: _, _, "ᾐ~ημενος";
    ),
    // Τρυπαω: 1 word (τρυπαω). Like Κορινθιαζομαι, except in 62 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, ….
    conjugation!("τρυπαω", 1, "~υ~αω", like Κορινθιαζομαι;
    stem lemma: "~ῡ~- like φοιτᾰω";
    stem imperfect: "~ῡ~- like φοιτᾰω";
    stem aorist_ind_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῡ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῡ~η- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ῡ~ησ- like βουλευω";
    stem pluperfect_act: "~ῡ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~ῡ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Μειδᾰω: 1 word (μειδᾰω). Like Εἰμῐ, except in 6 cells: ind_act_3 du, subj_act_1 sg, subj_act_3 du, present_imperative_act_2 du, imperfect_act_3 pl, aorist_subj_act_3 du.
    conjugation!("μειδᾰω", 1, "~ᾰω", like Εἰμῐ;
    stem lemma: "~ι- like μειδᾰω";
    stem imperfect: "~ι- like μειδᾰω";
    stem aorist_ind_act_1_sg: "~ιᾱσ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ιᾱσ- like ἀδησᾰ";
    ind_act_3: _, derived, _;
    subj_act_1: derived, _, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    imperfect_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, _;
    ),
    // Κᾰθημαι: 1 word (κᾰθημαι). Like Κορινθιαζομαι, except in 41 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("κᾰθημαι", 1, "~ᾰ~μαι", like Κορινθιαζομαι;
    stem pluperfect: "~α~- like κᾰθημαι";
    ind_act_1: "~ᾰ~μαι", _, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, derived, _;
    ind_pass_2: _, _, derived;
    ind_pass_3: derived, _, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_mid_2: derived, _, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, _, derived;
    present_imperative_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, derived;
    pluperfect_pass_2: derived, derived, derived;
    pluperfect_pass_3: derived, derived, derived;
    infinitive_pres: _, _, derived;
    participle_pres: _, _, derived;
    ),
    // Χρη: 1 word (χρη). Like Εἰμῐ, except in 13 cells: ind_act_1 sg, ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, imperfect_act_1 sg, ….
    conjugation!("χρη", 1, "~η", like Εἰμῐ;
    ind_act_1: "~η", _, _;
    ind_act_3: "~η", _, _;
    subj_act_3: "~ῃ|~ὴ ᾖ", _, _;
    opt_act_3: "~ειη|~ὴ εἴη", _, _;
    present_imperative_act_3: "~εὼν ἔστω|~εὼν ἤτω", _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: "~ησει", _, _;
    future_ind_mid_3: "~ησται", _, _;
    future_opt_act_3: "~ησοι", _, _;
    future_opt_mid_3: "~ησοιτο", _, _;
    infinitive_pres: "~ηναι|~ὴ εἶναι", _, _;
    infinitive_fut: "~ησειν", _, _;
    ),
    // Ἠλθον: 1 word (ἠλθον). Like Ἐφᾰγον, except in 24 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 pl, aorist_ind_act_3 sg, aorist_ind_act_3 pl, ….
    conjugation!("ἠλθον", 1, "ἠ~ον", like Ἐφᾰγον;
    ind_act_1: "ἠ~ον", _, _;
    aorist_ind_act_1: "ἠ~ον", _, "ἠ~ομεν";
    aorist_ind_act_2: _, _, "ἠ~ετε";
    aorist_ind_act_3: "ἠ~ε|ἠ~εν", _, "ἠ~ον";
    aorist_subj_act_1: "ἐ~ω", _, _;
    aorist_subj_act_2: "ἐ~ῃς", "ἐ~ητον", _;
    aorist_subj_act_3: "ἐ~ῃ", _, "ἐ~ωσῐ|ἐ~ωσῐν";
    aorist_opt_act_1: "ἐ~οιμῐ", _, "ἐ~οιμεν";
    aorist_opt_act_2: "ἐ~οις", "ἐ~οιτον", "ἐ~οιτε";
    aorist_opt_act_3: "ἐ~οι", "ἐ~οιτην", "ἐ~οιεν";
    aorist_imperative_act_2: "ἐ~ε", "ἐ~ετον", _;
    aorist_imperative_act_3: _, _, "ἐ~οντων";
    infinitive_aor: "ἐ~ειν", _, _;
    participle_aor: "ἐ~ων", _, _;
    ),
    // Ἀρνυμαι: 1 word (ἀρνυμαι). Like Πτᾰρνῠμαι, except in 24 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 pl, aorist_ind_act_3 sg, aorist_ind_act_3 pl, ….
    conjugation!("ἀρνυμαι", 1, "~νυμαι", like Πτᾰρνῠμαι;
    stem aorist_ind_act_1_sg: "~- like ἀρνυμαι";
    stem aorist_subj_act_1_sg: "~- like ἀρνυμαι";
    ind_act_1: "~νυμαι", _, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, derived, derived;
    aorist_opt_act_3: derived, derived, derived;
    aorist_imperative_act_2: derived, derived, _;
    aorist_imperative_act_3: _, _, derived;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Ἐπεφνον: 1 word (ἐπεφνον). Like Ἐφᾰγον, except in 37 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 pl, aorist_ind_act_3 sg, aorist_ind_act_3 pl, ….
    conjugation!("ἐπεφνον", 1, "ἐ~νον", like Ἐφᾰγον;
    stem pass_: "~ησ- like χρημᾰτῐζω";
    stem aorist_subj_act_1_sg: "~ν- like ἐπερχομαι";
    stem perfect_ind_mid_1_sg: "~α- like ἀναιρεω";
    ind_act_1: "ἐ~νον", _, _;
    aorist_ind_act_1: "ἐ~νον", _, "ἐ~νομεν";
    aorist_ind_act_2: _, _, "ἐ~νετε";
    aorist_ind_act_3: "ἐ~νε|ἐ~νεν", _, "ἐ~νον";
    aorist_subj_act_3: _, derived, _;
    perfect_ind_mid_2: "~ασαι", "~ασθον", _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "~ασθε";
    perfect_ind_pass_3: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "~ασο", _, "~ασθε";
    perfect_imperative_mid_3: _, _, "~ασθων";
    perfect_imperative_pass_2: _, _, "~ασθε";
    perfect_imperative_pass_3: "~ασθω", "~ασθων", "~ασθων";
    infinitive_perf: _, "~ᾱσθαι", _;
    ),
    // Πεπνῡμαι: 1 word (πεπνῡμαι). Like Εἰμῐ, except in 4 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("πεπνῡμαι", 1, "πε~μαι", like Εἰμῐ;
    stem aorist_ind_pass_1_sg: "~θητον- like ποιεω";
    stem pass: "~θ- like ποιεω";
    ind_act_1: "πε~μαι", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Περνημῐ: 1 word (περνημῐ). Like Εἰμῐ, except in 21 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_1 sg, future_ind_act_1 pl, ….
    conjugation!("περνημῐ", 1, "~νημῐ", like Εἰμῐ;
    stem pass_: "~ᾰθησ- like χρημᾰτῐζω";
    ind_act_1: "~νημῐ", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_1: "~ᾰσω", _, "~ᾰσομεν";
    future_ind_act_2: "~ᾰσεις", "~ᾰσετον", _;
    future_ind_act_3: _, _, "~ᾰσουσῐ|~ᾰσουσῐν";
    future_ind_mid_1: "~ᾰσομαι", _, _;
    future_ind_mid_2: "~ᾰσῃ|~ᾰσει", "~ᾰσεσθον", _;
    future_opt_act_1: "~ᾰσοιμῐ", _, "~ᾰσοιμεν";
    future_opt_act_2: "~ᾰσοις", "~ᾰσοιτον", _;
    future_opt_act_3: "~ᾰσοι", "~ᾰσοιτην", _;
    future_opt_mid_1: "~ᾰσοιμην", _, "~ᾰσοιμεθᾰ";
    infinitive_fut: "~ᾰᾱν|~ᾱμεν|~ᾱμεναι|~ᾰσμεν|~ᾰσμεναι", _, _;
    ),
    // Ἐπῐστᾰμαι: 1 word (ἐπῐστᾰμαι). Like Κᾰθημαι, except in 38 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_mid_1 sg, ….
    conjugation!("ἐπῐστᾰμαι", 1, "ἐ~ῐ~ᾰμαι", like Κᾰθημαι;
    stem pass: "~ι~ηθ- like μᾰρτῠρεω";
    ind_act_1: "ἐ~ῐ~ᾰμαι", _, _;
    ind_mid_1: "ἐ~ι~ᾰμαι", _, "ἐ~ι~ᾰμεθᾰ";
    ind_mid_2: "ἐ~ι~ᾰσαι|ἐ~ι~ᾳ|ἐ~ι~ῃ", "ἐ~ι~ᾰσθον", _;
    subj_mid_1: "ἐ~ι~ωμαι|ἐ~ι~ωμαι", _, _;
    subj_mid_2: "ἐ~ι~ῃ", "ἐ~ι~ησθον", _;
    opt_mid_1: "ἐ~ι~αιμην", _, "ἐ~ι~αιμεθᾰ";
    opt_mid_2: "ἐ~ι~αιο", _, "ἐ~ι~αισθε";
    opt_mid_3: "ἐ~ι~αιτο", "ἐ~ι~αισθην", "ἐ~ι~αιντο";
    present_imperative_mid_2: "ἐ~ι~ᾰσο|ἐ~ι~ω", _, "ἐ~ι~ᾰσθε";
    present_imperative_mid_3: _, _, "ἐ~ι~ᾰσθων";
    imperfect_mid_1: "ἠ~ι~ᾰμην", _, "ἠ~ι~ᾰμεθᾰ";
    imperfect_mid_2: "ἠ~ῐ~ω|ἠ~ῐ~ᾰσο", "ἠ~ι~ᾰσθον", _;
    imperfect_mid_3: "ἠ~ι~ᾰτο", _, "ἠ~ι~ᾰντο";
    future_ind_mid_1: "ἐ~ι~ησομαι", _, _;
    future_ind_mid_2: "ἐ~ι~ησῃ|ἐ~ι~ησει", "ἐ~ι~ησεσθον", _;
    future_opt_mid_1: "ἐ~ι~ησοιμην", _, "ἐ~ι~ησοιμεθᾰ";
    aorist_ind_pass_2: _, "ἠ~ι~ηθητον", _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Ἀρῐθμεω: 1 word (ἀρῐθμεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ἀρῐθμεω", 1, "ἀ~ῐ~εω", like Πεμπω;
    stem lemma: "~ι~- like ἀρῐθμεω";
    stem imperfect: "~ι~- like ἀρῐθμεω";
    stem future_ind_act_1_sg: "~ι~ησ- like ἀρῐθμεω";
    stem pass_: "~ι~ηθησ- like ἀρῐθμεω";
    stem aorist_ind_act_1_sg: "~ι~ησ- like ἀρῐθμεω";
    stem aorist_subj_act_1_sg: "~ι~ησ- like ᾰϊω";
    stem pass: "~ι~ηθ- like ἀρῐθμεω";
    stem perfect_ind_act_1_sg: "~ι~ηκ- like ἀρῐθμεω";
    stem perfect_ind_mid_2_sg: "~ι~ησ- like ἐρωτᾰω";
    stem pluperfect_act: "~ι~ηκ- like ἀρῐθμεω";
    stem pluperfect: "~ι~η- like ἐρωτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "ἠ~ι~ηθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἠ~ι~ημαι", _, _;
    perfect_ind_mid_3: "ἠ~ι~ηται", derived, "ἠ~ι~ηνται";
    perfect_ind_pass_1: _, _, "ἠ~ι~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_mid_1: _, _, "ἠ~ι~ημένοι ὦμεν";
    perfect_subj_mid_2: "ἠ~ι~ημένος ᾖς", "ἠ~ι~ημένω ἦτον", "ἠ~ι~ημένοι ἦτε";
    perfect_subj_mid_3: "ἠ~ι~ημένος ᾖ", _, "ἠ~ι~ημένοι ὦσῐ|ἠ~ι~ημένοι ὦσῐν";
    perfect_subj_pass_1: "ἠ~ι~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ἠ~ι~ημένος εἴην", _, "ἠ~ι~ημένοι εἴημεν";
    perfect_opt_mid_2: "ἠ~ι~ημένος εἴης", "ἠ~ι~ημένω εἴητον", "ἠ~ι~ημένοι εἴητε";
    perfect_opt_mid_3: "ἠ~ι~ημένος εἴη", "ἠ~ι~ημένω εἰήτην", "ἠ~ι~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "ἠ~ι~ημενος";
    ),
    // Προκειμαι: 1 word (προκειμαι). Like Κᾰθημαι, except in 35 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_mid_1 sg, ….
    conjugation!("προκειμαι", 1, "~~ειμαι", like Κᾰθημαι;
    ind_act_1: "~~ειμαι", _, _;
    ind_mid_1: "~~ειμαι", _, "~~ειμεθα";
    ind_mid_2: "~~εισαι", "~~εισθον", _;
    subj_mid_1: "~~ωμαι", _, _;
    subj_mid_2: "~~εῃ", "~~εησθον", _;
    subj_mid_3: _, _, "~~εωνται|~~ειωνται";
    opt_mid_1: "~~οιμην", _, "~~οιμεθᾰ";
    opt_mid_2: "~~οιο", _, "~~οισθε";
    opt_mid_3: "~~οιτο", "~~οισθην", "~~οιντο";
    present_imperative_mid_2: "~~εισο", _, "~~εισθον";
    present_imperative_mid_3: _, _, "~~εισθων";
    imperfect_mid_1: "~ε~ειμην|~υ~ειμην", _, "~ε~ειμεθα|~υ~ειμεθα";
    imperfect_mid_2: "~ε~εισο|~υ~εισο", "~ε~εισθον|~υ~εισθον", "~ε~εισθε|~υ~εισθε";
    imperfect_mid_3: "~ε~ειτο|~υ~ειτο", "~ε~εισθην|~υ~εισθην", "~ε~εατο|~υ~εατο";
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Ἐπισευω: 1 word (ἐπισευω). Like Κᾰθημαι, except in 37 cells: ind_act_1 sg, perfect_ind_mid_1 sg, perfect_ind_mid_3 sg, perfect_ind_mid_3 du, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, ….
    conjugation!("ἐπισευω", 1, "~ι~ευω", like Κᾰθημαι;
    stem perfect_ind_mid_2_sg: "~ι~ῠσ- like ἐλπω";
    stem pluperfect: "~ε~ῠ- like ἀνῐστημῐ";
    ind_act_1: "~ι~ευω", _, _;
    perfect_ind_mid_1: "~ι~ῠμαι", _, _;
    perfect_ind_mid_3: "~ι~ῠται", derived, "~ι~ῠνται";
    perfect_ind_pass_1: _, _, "~ι~ῠμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, _;
    perfect_subj_mid_1: "~ι~ύμενος ὦ", _, "~ι~ύμενοι ὦμεν";
    perfect_subj_mid_2: "~ι~ύμενος ᾖς", "~ι~ύμενω ἦτον", "~ι~ύμενοι ἦτε";
    perfect_subj_mid_3: "~ι~ύμενος ᾖ", _, "~ι~ύμενοι ὦσῐ|~ι~ύμενοι ὦσῐν";
    perfect_opt_mid_1: "~ι~ύμενος εἴην", _, "~ι~ύμενοι εἴημεν";
    perfect_opt_mid_2: "~ι~ύμενος εἴης", "~ι~ύμενω εἴητον", "~ι~ύμενοι εἴητε";
    perfect_opt_mid_3: "~ι~ύμενος εἴη", "~ι~ύμενω εἰήτην", "~ι~ύμενοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: _, _, derived;
    pluperfect_mid_3: _, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, "~ι~υμενος", _;
    ),
    // Δειμᾰτοω: 1 word (δειμᾰτοω). Like Λοιπογρᾰφεω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("δειμᾰτοω", 1, "~ᾰ~οω", like Λοιπογρᾰφεω;
    stem lemma: "~α~- like γῡροω";
    stem imperfect: "~α~ου- like γῡροω";
    stem future_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass_: "~α~ωθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass: "~α~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~α~ωκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~ω- like ποιεω";
    stem perfect_ind_mid_2_sg: "~α~ωσ- like βουλευω";
    stem pluperfect_act: "~α~ωκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κορυσσω: 1 word (κορυσσω). Like Ἐφᾰγον, except in 40 cells: ind_act_1 sg, imperfect_act_3 pl, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, ….
    conjugation!("κορυσσω", 1, "~υσσω", like Ἐφᾰγον;
    stem imperfect: "~ῠσσ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~ῠσσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσσ- like ποιεω";
    ind_act_1: "~υσσω", _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_pass_1: "%ε~υθμαι", _, "%ε~υθμεθᾰ";
    perfect_ind_pass_2: "%ε~ῠσαι", "%ε~ῠσθον", "%ε~ῠσθε";
    perfect_ind_pass_3: "%ε~ῠσται", "%ε~ῠσθον", "%ε~ῠθᾰται";
    perfect_subj_pass_1: "%ε~υθμένος ὦ", _, "%ε~υθμένοι ὦμεν";
    perfect_subj_pass_2: "%ε~υθμένος ᾖς", "%ε~υθμένω ἦτον", "%ε~υθμένοι ἦτε";
    perfect_subj_pass_3: "%ε~υθμένος ᾖ", "%ε~υθμένω ἦτον", "%ε~υθμένοι ὦσῐ|%ε~υθμένοι ὦσῐν";
    perfect_opt_pass_1: "%ε~υθμένος εἴην", _, "%ε~υθμένοι εἴημεν";
    perfect_opt_pass_2: "%ε~υθμένος εἴης", "%ε~υθμένω εἴητον", "%ε~υθμένοι εἴητε";
    perfect_opt_pass_3: "%ε~υθμένος εἴη", "%ε~υθμένω εἰήτην", "%ε~υθμένοι εἴησᾰν";
    perfect_imperative_pass_2: "%ε~ῠσο", "%ε~ῠσθον", "%ε~ῠσθε";
    perfect_imperative_pass_3: "%ε~ῠσθω", "%ε~ῠσθων", "%ε~ῠσθων";
    ),
    // Κεκᾰδον: 1 word (κεκᾰδον). Like Κᾰθημαι, except in 17 cells: ind_act_1 sg, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, ….
    conjugation!("κεκᾰδον", 1, "~ᾰ~ον", like Κᾰθημαι;
    stem aorist_ind_act_1_sg: "~ᾰ~- like ἀντεχω";
    stem aorist_subj_act_1_sg: "~ᾰ~- like κεκᾰδον";
    ind_act_1: "~ᾰ~ον", _, _;
    future_ind_act_1: "~α~ησω", _, "~α~ησομεν";
    future_ind_act_2: "~α~ησεις", "~α~ησετον", _;
    future_ind_act_3: _, _, "~α~ησουσῐ|~α~ησουσῐν";
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Ἀπιστεω: 1 word (ἀπιστεω). Like Κεκᾰδον, except in 31 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ἀπιστεω", 1, "ἀ~ι~εω", like Κεκᾰδον;
    stem lemma: "~ῐ~- like ἀρῐθμεω";
    stem imperfect: "~ῐ~- like ἀρῐθμεω";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ἀρῐθμεω";
    stem pass_: "~ῐ~ηθησ- like ἀρῐθμεω";
    stem aorist_ind_act_1_sg: "~ῐ~ησ- like ἀρῐθμεω";
    stem aorist_subj_act_1_sg: "~ῐ~ησ- like ᾰϊω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Χᾰριζω: 1 word (χᾰριζω). Like Ἐφᾰγον, except in 3 cells: ind_act_1 sg, future_ind_act_3 du, aorist_subj_act_3 du.
    conjugation!("χᾰριζω", 1, "~ιζω", like Ἐφᾰγον;
    stem future_ind_act_1_sg: "~ῐ- like χᾰριζω";
    stem aorist_ind_act_1_sg: "~ῐσ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ῐσ- like ἀδησᾰ";
    ind_act_1: "~ιζω", _, _;
    future_ind_act_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Τελεθω: 1 word (τελεθω). Like Εἰμῐ, except in 6 cells: ind_act_3 du, subj_act_1 sg, subj_mid_3 du, present_imperative_act_2 du, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("τελεθω", 1, "~ω", like Εἰμῐ;
    stem lemma: "~εσκ- like τελεθω";
    ind_act_3: _, derived, _;
    subj_act_1: derived, _, _;
    subj_mid_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Φθιω: 1 word (φθιω). Like Πῠρσαινω, except in 104 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("φθιω", 1, "~ιω", like Πῠρσαινω;
    stem lemma: "~ῐν- like βουλευω";
    stem imperfect: "~ῐν- like βουλευω";
    stem aorist_ind_act_1_sg: "~- like φθιω";
    stem aorist_ind_pass_1_sg: "~ῐθητον- like ποιεω";
    stem pass: "~ῐθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῐνηκ- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: "~ῑσω|~εισω|~ῐνησω", _, "~ῑσομεν|~εισομεν|~ῐνησομεν";
    future_ind_act_2: "~ῑσεις|~εισεις|~ῐνησεις", "~ῑσετον|~εισετον|~ῐνησετον", "~ῑσετε|~εισετε|~ῐνησετε";
    future_ind_act_3: "~ῑσει|~εισει|~ῐνησει", _, "~ῑσουσῐ|~ῑσουσῐν|~εισουσῐ|~εισουσῐν|~ῐνησουσῐ|~ῐνησουσῐν";
    future_ind_mid_1: "~ῑσομαι|~εισομαι|~ῐνησομαι", _, "~ῑσομεθᾰ|~εισομεθᾰ|~ῐνησομεθᾰ";
    future_ind_mid_2: "~ῑσῃ|~ῑσει|~εισῃ|~εισει|~ῐνησῃ|~ῐνησει", "~ῑσεσθον|~εισεσθον|~ῐνησεσθον", "~ῑσεσθε|~εισεσθε|~ῐνησεσθε";
    future_ind_mid_3: "~ῑσεται|~εισεται|~ῐνησεται", _, "~ῑσονται|~εισονται|~ῐνησονται";
    future_opt_act_1: "~ῑσοιμῐ|~εισοιμῐ|~ῐνησοιμῐ", _, "~ῑσοιμεν|~εισοιμεν|~ῐνησοιμεν";
    future_opt_act_2: "~ῑσοις|~εισοις|~ῐνησοις", "~ῑσοιτον|~εισοιτον|~ῐνησοιτον", "~ῑσοιτε|~εισοιτε|~ῐνησοιτε";
    future_opt_act_3: "~ῑσοι|~εισοι|~ῐνησοι", "~ῑσοιτην|~εισοιτην|~ῐνησοιτην", "~ῑσοιεν|~εισοιεν|~ῐνησοιεν";
    future_opt_mid_1: "~ῑσοιμην|~εισοιμην|~ῐνησοιμην", _, "~ῑσοιμεθᾰ|~εισοιμεθᾰ|~ῐνησοιμεθᾰ";
    future_opt_mid_2: "~ῑσοιο|~εισοιο|~ῐνησοιο", "~ῑσοισθον|~εισοισθον|~ῐνησοισθον", "~ῑσοισθε|~εισοισθε|~ῐνησοισθε";
    future_opt_mid_3: "~ῑσοιτο|~εισοιτο|~ῐνησοιτο", "~ῑσοισθην|~εισοισθην|~ῐνησοισθην", "~ῑσοιντο|~εισοιντο|~ῐνησοιντο";
    aorist_subj_act_1: "~ῑσω|~εισω|~ῐνησω", _, "~ῑσωμεν|~εισωμεν|~ῐνησωμεν";
    aorist_subj_act_2: "~ῑσῃς|~εισῃς|~ῐνησῃς", "~ῑσητον|~εισητον|~ῐνησητον", "~ῑσητε|~εισητε|~ῐνησητε";
    aorist_subj_act_3: "~ῑσῃ|~εισῃ|~ῐνησῃ", _, "~ῑσωσῐ|~ῑσωσῐν|~εισωσῐ|~εισωσῐν|~ῐνησωσῐ|~ῐνησωσῐν";
    aorist_subj_mid_1: "~ῑσωμαι|~εισωμαι|~ῐνησωμαι", _, "~ῑσωμεθᾰ|~εισωμεθᾰ|~ῐνησωμεθᾰ";
    aorist_subj_mid_2: _, "~ῑσησθον|~εισησθον|~ῐνησησθον", "~ῑσησθε|~εισησθε|~ῐνησησθε";
    aorist_subj_mid_3: "~ῑσηται|~εισηται|~ῐνησηται", _, "~ῑσωνται|~εισωνται|~ῐνησωνται";
    aorist_opt_act_1: "~ῑσαιμῐ|~εισαιμῐ|~ῐνησαιμῐ", _, "~ῑσαιμεν|~εισαιμεν|~ῐνησαιμεν";
    aorist_opt_act_2: "~ῑσειᾰς|~ῑσαις|~εισειᾰς|~εισαις|~ῐνησειᾰς|~ῐνησαις", "~ῑσαιτον|~εισαιτον|~ῐνησαιτον", "~ῑσαιτε|~εισαιτε|~ῐνησαιτε";
    aorist_opt_act_3: "~ῑσειε|~ῑσειεν|~ῑσαι|~εισειε|~εισειεν|~εισαι|~ῐνησειε|~ῐνησειεν|~ῐνησαι", "~ῑσαιτην|~εισαιτην|~ῐνησαιτην", "~ῑσειᾰν|~ῑσαιεν|~εισειᾰν|~εισαιεν|~ῐνησειᾰν|~ῐνησαιεν";
    aorist_opt_mid_1: "~ῑσαιμην|~εισαιμην|~ῐνησαιμην", _, "~ῑσαιμεθᾰ|~εισαιμεθᾰ|~ῐνησαιμεθᾰ";
    aorist_opt_mid_2: "~ῑσαιο|~εισαιο|~ῐνησαιο", "~ῑσαισθον|~εισαισθον|~ῐνησαισθον", "~ῑσαισθε|~εισαισθε|~ῐνησαισθε";
    aorist_opt_mid_3: "~ῑσαιτο|~εισαιτο|~ῐνησαιτο", "~ῑσαισθην|~εισαισθην|~ῐνησαισθην", "~ῑσαιντο|~εισαιντο|~ῐνησαιντο";
    aorist_imperative_act_2: "~ῑσον|~εισον|~ῐνησον", "~ῑσᾰτον|~εισᾰτον|~ῐνησᾰτον", "~ῑσᾰτε|~εισᾰτε|~ῐνησᾰτε";
    aorist_imperative_act_3: "~ῑσᾰτω|~εισᾰτω|~ῐνησᾰτω", "~ῑσᾰτων|~εισᾰτων|~ῐνησᾰτων", "~ῑσᾰντων|~εισᾰντων|~ῐνησᾰντων";
    aorist_imperative_mid_2: "~ῑσαι|~εισαι|~ῐνησαι", "~ῑσᾰσθον|~εισᾰσθον|~ῐνησᾰσθον", "~ῑσᾰσθε|~εισᾰσθε|~ῐνησᾰσθε";
    aorist_imperative_mid_3: "~ῑσᾰσθω|~εισᾰσθω|~ῐνησᾰσθω", "~ῑσᾰσθων|~εισᾰσθων|~ῐνησᾰσθων", _;
    infinitive_fut: "~ῑσειν|~εισειν|~ῐνησειν", "~ῑσεσθαι|~εισεσθαι|~ῐνησεσθαι", _;
    infinitive_aor: "~ῑσαι|~εισαι|~ῐνησαι", "~ῑσᾰσθαι|~εισᾰσθαι|~ῐνησᾰσθαι", _;
    participle_fut: "~ῑσων|~εισων|~ῐνησων", "~ῑσομενος|~εισομενος|~ῐνησομενος", _;
    participle_aor: "~ῑσᾱς|~εισᾱς|~ῐνησᾱς", "~ῑσᾰμενος|~εισᾰμενος|~ῐνησᾰμενος", _;
    ),
    // Οικειοομαι: 1 word (οικειοομαι). Like Μᾰρνᾰμαι, except in 41 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("οικειοομαι", 1, "οι~οομαι", like Μᾰρνᾰμαι;
    ind_act_1: "οι~οομαι", _, _;
    ind_mid_1: "οἰ~ουμαι", _, "οἰ~ουμεθᾰ";
    ind_mid_2: "οἰ~οι", "οἰ~ουσθον", _;
    ind_pass_2: _, _, "οἰ~ουσθε";
    ind_pass_3: "οἰ~ουται", _, "οἰ~ουνται";
    subj_mid_1: "οἰ~ωμαι", _, _;
    subj_mid_2: "οἰ~οι", "οἰ~ωσθον", _;
    subj_pass_1: _, _, "οἰ~ωμεθᾰ";
    subj_pass_2: "οἰ~οι", _, "οἰ~ωσθε";
    subj_pass_3: "οἰ~ωται", _, "οἰ~ωνται";
    opt_mid_1: "οἰ~οιμην", _, "οἰ~οιμεθᾰ";
    opt_mid_2: "οἰ~οιο", _, "οἰ~οισθε";
    opt_mid_3: "οἰ~οιτο", "οἰ~οισθην", "οἰ~οιντο";
    opt_pass_2: _, "οἰ~οισθον", _;
    present_imperative_mid_2: "οἰ~ου", _, "οἰ~ουσθε";
    present_imperative_mid_3: _, _, "οἰ~ουσθων";
    present_imperative_pass_2: _, _, "οἰ~ουσθε";
    present_imperative_pass_3: "οἰ~ουσθω", "οἰ~ουσθων", "οἰ~ουσθων";
    imperfect_mid_1: "ᾠ~ουμην", _, "ᾠ~ουμεθᾰ";
    imperfect_mid_2: "ᾠ~ου", "ᾠ~ουσθον", _;
    imperfect_mid_3: "ᾠ~ουτο", _, "ᾠ~ουντο";
    imperfect_pass_2: _, _, "ᾠ~ουσθε";
    imperfect_pass_3: _, "ᾠ~ουσθην", _;
    infinitive_pres: _, _, "οἰ~ουσθαι";
    participle_pres: _, _, "οἰ~ουμενος";
    ),
    // Συγκᾰκουργεω: 1 word (συγκᾰκουργεω). Like Πεμπω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("συγκᾰκουργεω", 1, "~υγ~εω", like Πεμπω;
    stem lemma: "~ῠγ~- like ποιεω";
    stem imperfect: "~ῠνε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass_: "~ῠγ~ηθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ῠνε~ησ- like εὐλογεω";
    stem aorist_subj_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass: "~ῠγ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠγ%ε~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ῠγ%ε~η- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ῠγ%ε~ησ- like ἐλπω";
    stem pluperfect_act: "~ῠγ%ε~ηκ- like σκοπεω";
    stem pluperfect: "~ῠγ%ε~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, "~ῠνε~ηθητον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Γεγονοι: 1 word (γεγονοι). Like Κᾰθημαι, except in 36 cells: ind_act_1 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, ….
    conjugation!("γεγονοι", 1, "~ο~οι", like Κᾰθημαι;
    stem perfect_ind_act_1_sg: "~ο~- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ε~η- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ε~ησ- like ἐλπω";
    ind_act_1: "~ο~οι", _, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    infinitive_perf: _, _, derived;
    ),
    // Γεγενησαι: 1 word (γεγενησαι). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενησαι", 1, "~ε~ησαι", like Γεγονοι;
    ind_act_1: "~ε~ησαι", _, _;
    ),
    // Γεγενηται: 1 word (γεγενηται). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενηται", 1, "~ε~ηται", like Γεγονοι;
    ind_act_1: "~ε~ηται", _, _;
    ),
    // Γεγενησθω: 1 word (γεγενησθω). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενησθω", 1, "~ε~ησθω", like Γεγονοι;
    ind_act_1: "~ε~ησθω", _, _;
    ),
    // Γεγενησο: 1 word (γεγενησο). Like Εἰμῐ, except in 31 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, ….
    conjugation!("γεγενησο", 1, "~ενησο", like Εἰμῐ;
    stem perfect_ind_act_1_sg: "~ον- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ενη- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ενησ- like ἐλπω";
    ind_act_1: "~ενησο", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Γεγενησθον: 1 word (γεγενησθον). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενησθον", 1, "~ε~ησθον", like Γεγονοι;
    ind_act_1: "~ε~ησθον", _, _;
    ),
    // Γεγενησθων: 1 word (γεγενησθων). Like Γεγενησθω with `` after each pattern (`ν` after ω), except in 2 cells: perfect_imperative_act_3 sg, perfect_imperative_pass_3 sg.
    conjugation!("γεγενησθων", 1, "~ε~ησθων", like Γεγενησθω with "", "ν" after "ω";
    perfect_imperative_act_3: "~ο~ετω", _, _;
    perfect_imperative_pass_3: "~ε~ησθω", _, _;
    ),
    // Γεγενηνται: 1 word (γεγενηνται). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενηνται", 1, "~ε~ηνται", like Γεγονοι;
    ind_act_1: "~ε~ηνται", _, _;
    ),
    // Γεγενησθε: 1 word (γεγενησθε). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενησθε", 1, "~ε~ησθε", like Γεγονοι;
    ind_act_1: "~ε~ησθε", _, _;
    ),
    // Γεγενημεθα: 1 word (γεγενημεθα). Like Γεγονοι, except in 1 cell: ind_act_1 sg.
    conjugation!("γεγενημεθα", 1, "~ε~ημεθα", like Γεγονοι;
    ind_act_1: "~ε~ημεθα", _, _;
    ),
    // Τεθνηκας: 1 word (τεθνηκας). Like Εἰμῐ, except in 4 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("τεθνηκας", 1, "~ας", like Εἰμῐ;
    stem perfect_ind_act_1_sg: "~- like ἀναιρεω";
    ind_act_1: "~ας", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Τεθνηκῃ: 1 word (τεθνηκῃ). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκῃ", 1, "~ῃ", like Τεθνηκας;
    ind_act_1: "~ῃ", _, _;
    ),
    // Τεθνηκοι: 1 word (τεθνηκοι). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκοι", 1, "~οι", like Τεθνηκας;
    ind_act_1: "~οι", _, _;
    ),
    // Τεθνηκοιη: 1 word (τεθνηκοιη). Like Τεθνηκοι with `` after each pattern (`η` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιη", 1, "~οιη", like Τεθνηκοι with "", "η" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιμι: 1 word (τεθνηκοιμι). Like Τεθνηκοι with `` after each pattern (`μι` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιμι", 1, "~οιμι", like Τεθνηκοι with "", "μι" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιην: 1 word (τεθνηκοιην). Like Τεθνηκοι with `` after each pattern (`ην` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιην", 1, "~οιην", like Τεθνηκοι with "", "ην" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοις: 1 word (τεθνηκοις). Like Τεθνηκοι with `` after each pattern (`ς` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοις", 1, "~οις", like Τεθνηκοι with "", "ς" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιης: 1 word (τεθνηκοιης). Like Τεθνηκοι with `` after each pattern (`ης` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιης", 1, "~οιης", like Τεθνηκοι with "", "ης" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκῃς: 1 word (τεθνηκῃς). Like Τεθνηκῃ with `` after each pattern (`ς` after ῃ).
    conjugation!("τεθνηκῃς", 1, "~ῃς", like Τεθνηκῃ with "", "ς" after "ῃ";
    ),
    // Τεθνηκετω: 1 word (τεθνηκετω). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκετω", 1, "~ετω", like Τεθνηκας;
    ind_act_1: "~ετω", _, _;
    ),
    // Τεθνηκαμεν: 1 word (τεθνηκαμεν). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκαμεν", 1, "~αμεν", like Τεθνηκας;
    ind_act_1: "~αμεν", _, _;
    ),
    // Τεθνηκωμεν: 1 word (τεθνηκωμεν). Like Θωᾰω with `μεν` after each pattern, except in 90 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωμεν", 1, "~ωμεν", like Θωᾰω with "μεν";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", "~ετε";
    perfect_imperative_act_3: "~ετω", "~ετων", "~οντων";
    infinitive_pres: derived, _, derived;
    infinitive_perf: "~εναι", _, _;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκοιμεν: 1 word (τεθνηκοιμεν). Like Τεθνηκοι with `` after each pattern (`μεν` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιμεν", 1, "~οιμεν", like Τεθνηκοι with "", "μεν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκατε: 1 word (τεθνηκατε). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκατε", 1, "~ατε", like Τεθνηκας;
    ind_act_1: "~ατε", _, _;
    ),
    // Τεθνηκητε: 1 word (τεθνηκητε). Like Χρη with `τε` after each pattern, except in 31 cells: ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, future_ind_act_3 sg, future_ind_mid_3 sg, ….
    conjugation!("τεθνηκητε", 1, "~ητε", like Χρη with "τε";
    ind_act_3: derived, _, _;
    subj_act_3: derived, _, _;
    opt_act_3: derived, _, _;
    present_imperative_act_3: derived, _, _;
    future_ind_act_3: derived, _, _;
    future_ind_mid_3: derived, _, _;
    future_opt_act_3: derived, _, _;
    future_opt_mid_3: derived, _, _;
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", "~ετε";
    perfect_imperative_act_3: "~ετω", "~ετων", "~οντων";
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιτε: 1 word (τεθνηκοιτε). Like Τεθνηκοι with `` after each pattern (`τε` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιτε", 1, "~οιτε", like Τεθνηκοι with "", "τε" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκετε: 1 word (τεθνηκετε). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκετε", 1, "~ετε", like Τεθνηκας;
    ind_act_1: "~ετε", _, _;
    ),
    // Τεθνηκασι: 1 word (τεθνηκασι). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκασι", 1, "~ασι", like Τεθνηκας;
    ind_act_1: "~ασι", _, _;
    ),
    // Τεθνηκασιν: 1 word (τεθνηκασιν). Like Τεθνηκασι with `` after each pattern (`ν` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκασιν", 1, "~ασιν", like Τεθνηκασι with "", "ν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκωσι: 1 word (τεθνηκωσι). Like Θωᾰω with `σι` after each pattern, except in 90 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωσι", 1, "~ωσι", like Θωᾰω with "σι";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", "~ετε";
    perfect_imperative_act_3: "~ετω", "~ετων", "~οντων";
    infinitive_pres: derived, _, derived;
    infinitive_perf: "~εναι", _, _;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκωσιν: 1 word (τεθνηκωσιν). Like Θωᾰω with `σιν` after each pattern, except in 90 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωσιν", 1, "~ωσιν", like Θωᾰω with "σιν";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", "~ετε";
    perfect_imperative_act_3: "~ετω", "~ετων", "~οντων";
    infinitive_pres: derived, _, derived;
    infinitive_perf: "~εναι", _, _;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκοιεν: 1 word (τεθνηκοιεν). Like Τεθνηκοι with `` after each pattern (`εν` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιεν", 1, "~οιεν", like Τεθνηκοι with "", "εν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοντων: 1 word (τεθνηκοντων). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκοντων", 1, "~οντων", like Τεθνηκας;
    ind_act_1: "~οντων", _, _;
    ),
    // Τεθνηκατον: 1 word (τεθνηκατον). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκατον", 1, "~ατον", like Τεθνηκας;
    ind_act_1: "~ατον", _, _;
    ),
    // Τεθνηκητον: 1 word (τεθνηκητον). Like Χρη with `τον` after each pattern, except in 31 cells: ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, future_ind_act_3 sg, future_ind_mid_3 sg, ….
    conjugation!("τεθνηκητον", 1, "~ητον", like Χρη with "τον";
    ind_act_3: derived, _, _;
    subj_act_3: derived, _, _;
    opt_act_3: derived, _, _;
    present_imperative_act_3: derived, _, _;
    future_ind_act_3: derived, _, _;
    future_ind_mid_3: derived, _, _;
    future_opt_act_3: derived, _, _;
    future_opt_mid_3: derived, _, _;
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", "~ετε";
    perfect_imperative_act_3: "~ετω", "~ετων", "~οντων";
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιτον: 1 word (τεθνηκοιτον). Like Τεθνηκοι with `` after each pattern (`τον` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιτον", 1, "~οιτον", like Τεθνηκοι with "", "τον" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκοιτην: 1 word (τεθνηκοιτην). Like Τεθνηκοι with `` after each pattern (`την` after ι), except in 2 cells: perfect_opt_act_3 sg, infinitive_perf act.
    conjugation!("τεθνηκοιτην", 1, "~οιτην", like Τεθνηκοι with "", "την" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    infinitive_perf: "~εναι", _, _;
    ),
    // Τεθνηκετον: 1 word (τεθνηκετον). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκετον", 1, "~ετον", like Τεθνηκας;
    ind_act_1: "~ετον", _, _;
    ),
    // Τεθνηκετων: 1 word (τεθνηκετων). Like Τεθνηκετω with `` after each pattern (`ν` after ω), except in 1 cell: perfect_imperative_act_3 sg.
    conjugation!("τεθνηκετων", 1, "~ετων", like Τεθνηκετω with "", "ν" after "ω";
    perfect_imperative_act_3: "~ετω", _, _;
    ),
    // Κιδνᾰμαι: 1 word (κιδνᾰμαι). Like Κορινθιαζομαι, except in 31 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("κιδνᾰμαι", 1, "~ι~ᾰμαι", like Κορινθιαζομαι;
    stem imperfect: "~ῐ~ᾰ- like ἐρᾰμαι";
    ind_act_1: "~ι~ᾰμαι", _, _;
    ind_mid_1: "~ῐ~ᾰμαι", _, "~ῐ~ᾰμεθᾰ";
    ind_mid_2: "~ῐ~ᾰσαι", "~ῐ~ᾰσθον", _;
    ind_pass_2: _, _, "~ῐ~ᾰσθε";
    ind_pass_3: "~ῐ~ᾰται", _, "~ῐ~ᾰνται";
    opt_mid_1: "~ῐ~αιμην", _, "~ῐ~αιμεθᾰ";
    opt_mid_2: "~ῐ~αιο", _, "~ῐ~αισθε";
    opt_mid_3: "~ῐ~αιτο", "~ῐ~αισθην", "~ῐ~αιντο";
    opt_pass_2: _, "~ῐ~αισθον", _;
    present_imperative_mid_2: "~ῐ~ᾰσο|~ῐ~ω", _, "~ῐ~ᾰσθε";
    present_imperative_mid_3: _, _, "~ῐ~ᾰσθων";
    present_imperative_pass_2: _, _, "~ῐ~ᾰσθε";
    present_imperative_pass_3: "~ῐ~ᾰσθω", "~ῐ~ᾰσθων", "~ῐ~ᾰσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~ῐ~ᾰσθαι";
    participle_pres: _, _, "~ῐ~ᾰμενος";
    ),
    // Κολυμβαω: 1 word (κολυμβαω). Like Κᾰθημαι, except in 15 cells: ind_act_3 du, subj_act_1 sg, subj_act_3 du, present_imperative_act_2 du, imperfect_act_3 pl, future_ind_act_3 du, ….
    conjugation!("κολυμβαω", 1, "~υ~αω", like Κᾰθημαι;
    stem lemma: "~ῠ~- like μειδᾰω";
    stem imperfect: "~ῠ~- like μειδᾰω";
    stem future_ind_act_1_sg: "~ῠ~ησ- like κολυμβαω";
    stem aorist_ind_act_1_sg: "~ῠ~ησ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ῠ~ησ- like ἀδησᾰ";
    ind_act_3: _, derived, _;
    subj_act_1: derived, _, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    imperfect_act_3: _, _, derived;
    future_ind_act_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Δῐκειν: 1 word (δῐκειν). Like Ἐφᾰγον, except in 3 cells: ind_act_1 sg, aorist_ind_act_3 sg, aorist_subj_act_3 du.
    conjugation!("δῐκειν", 1, "~ειν", like Ἐφᾰγον;
    stem aorist_subj_act_1_sg: "~- like ἐπερχομαι";
    ind_act_1: "~ειν", _, _;
    aorist_ind_act_3: "ἐ~ε|ἐ~εν", _, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Διπλᾰσῐοομαι: 1 word (διπλᾰσῐοομαι). Like Κορινθιαζομαι, except in 21 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("διπλᾰσῐοομαι", 1, "~ι~οομαι", like Κορινθιαζομαι;
    ind_act_1: "~ι~οομαι", _, _;
    ind_mid_1: "~ῐ~ουμαι", _, "~ῐ~ουμεθᾰ";
    ind_mid_2: "~ῐ~οι", "~ῐ~ουσθον", _;
    ind_pass_2: _, _, "~ῐ~ουσθε";
    ind_pass_3: "~ῐ~ουται", _, "~ῐ~ουνται";
    subj_mid_2: "~ῐ~οι", "~ῐ~ωσθον", _;
    subj_pass_2: "~ῐ~οι", _, "~ῐ~ωσθε";
    subj_pass_3: "~ῐ~ωται", _, _;
    present_imperative_mid_2: _, _, "~ῐ~ουσθε";
    present_imperative_mid_3: _, _, "~ῐ~ουσθων";
    present_imperative_pass_2: _, _, "~ῐ~ουσθε";
    present_imperative_pass_3: "~ῐ~ουσθω", "~ῐ~ουσθων", "~ῐ~ουσθων";
    infinitive_pres: _, _, "~ῐ~ουσθαι";
    participle_pres: _, _, "~ῐ~ουμενος";
    ),
    // Λαλαχευομαι: 1 word (λαλαχευομαι). Like Λαλαγεω, except in 126 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("λαλαχευομαι", 1, "~α~α~ομαι", like Λαλαγεω;
    stem imperfect: "~ᾰ~ᾰ~- like λαλαχευομαι";
    stem pass_: "~ᾰ~ᾰ~θησ- like χρημᾰτῐζω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~θητον- like ποιεω";
    stem pass: "~ᾰ~ᾰ~θ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ε~ᾰλᾰ~- like λαλαχευομαι";
    stem perfect_ind_mid_2_sg: "~ε~ᾰλᾰ~σ- like λαλαχευομαι";
    stem pluperfect: "~ε~ᾰλᾰ~- like λαλαχευομαι";
    ind_act_1: "~α~α~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_1: "~ᾰ~ᾰ~ομαι", _, "~ᾰ~ᾰ~ομεθᾰ";
    ind_pass_2: "~ᾰ~ᾰ~ῃ|~ᾰ~ᾰ~ει", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~εσθε";
    ind_pass_3: "~ᾰ~ᾰ~εται", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~ονται";
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: _, derived, _;
    subj_pass_1: "~ᾰ~ᾰ~ωμαι", _, _;
    subj_pass_2: "~ᾰ~ᾰ~ῃ", "~ᾰ~ᾰ~ησθον", _;
    subj_pass_3: _, "~ᾰ~ᾰ~ησθον", _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_1: "~ᾰ~ᾰ~οιμην", _, "~ᾰ~ᾰ~οιμεθᾰ";
    opt_pass_2: "~ᾰ~ᾰ~οιο", _, "~ᾰ~ᾰ~οισθε";
    opt_pass_3: "~ᾰ~ᾰ~οιτο", "~ᾰ~ᾰ~οισθην", "~ᾰ~ᾰ~οιντο";
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: "~ᾰ~ᾰ~ου", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~εσθε";
    present_imperative_pass_3: "~ᾰ~ᾰ~εσθω", "~ᾰ~ᾰ~εσθων", "~ᾰ~ᾰ~εσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, _, derived;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    future_opt_mid_1: derived, _, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, derived, derived;
    aorist_opt_act_3: derived, derived, derived;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_act_2: derived, derived, _;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    infinitive_pres: derived, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, derived;
    participle_aor: derived, derived, _;
    ),
    // Μικρογρᾰφεω: 1 word (μικρογρᾰφεω). Like Διπλᾰσῐοομαι, except in 21 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, ….
    conjugation!("μικρογρᾰφεω", 1, "~ι~εω", like Διπλᾰσῐοομαι;
    stem lemma: "~ῐ~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Λῐνοστᾰτεω: 1 word (λῐνοστᾰτεω). Like Προσκᾰλεω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λῐνοστᾰτεω", 1, "~ῐ~ᾰ~εω", like Προσκᾰλεω;
    stem lemma: "~ι~α~- like ποιεω";
    stem imperfect: "~ι~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass_: "~ι~α~ηθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ι~α~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass: "~ι~α~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ελι~α~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ελι~α~η- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ελι~α~ησ- like ἐλπω";
    stem pluperfect_act: "~ελι~α~ηκ- like σκοπεω";
    stem pluperfect: "~ελι~α~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀδησᾰ: 1 word (ἀδησᾰ). Like Ἐφᾰγον, except in 7 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 pl, aorist_ind_act_3 sg, aorist_ind_act_3 pl, ….
    conjugation!("ἀδησᾰ", 1, "~σᾰ", like Ἐφᾰγον;
    stem aorist_subj_act_1_sg: "~σ- like ἀδησᾰ";
    stem perfect_ind_act_1_sg: "~κ- like ἀναιρεω";
    ind_act_1: "~σᾰ", _, _;
    aorist_ind_act_1: "~σᾰ", _, "~σᾰμεν";
    aorist_ind_act_2: _, _, "~σᾰτε";
    aorist_ind_act_3: "~σε|~σεν", _, "~σᾰν";
    aorist_subj_act_3: _, derived, _;
    ),
    // Ἰχᾰνᾰω: 1 word (ἰχᾰνᾰω). Like Μικρογρᾰφεω, except in 20 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("ἰχᾰνᾰω", 1, "~ᾰ~ᾰω", like Μικρογρᾰφεω;
    stem lemma: "~α~- like φοιτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Μᾰστῐγοω: 1 word (μᾰστῐγοω). Like Λαλαχευομαι, except in 81 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("μᾰστῐγοω", 1, "~ᾰ~ῐ~οω", like Λαλαχευομαι;
    stem lemma: "~α~ι~- like βουλευω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, derived;
    imperfect_pass_3: derived, derived, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_2: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_pass_1: derived, _, derived;
    perfect_ind_pass_2: derived, derived, derived;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_pass_1: derived, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_pass_2: derived, derived, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, derived;
    pluperfect_pass_2: derived, derived, derived;
    pluperfect_pass_3: derived, derived, derived;
    ),
    // Τρωγλοδῠτεω: 1 word (τρωγλοδῠτεω). Like Πεμπω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("τρωγλοδῠτεω", 1, "~ῠ~εω", like Πεμπω;
    stem lemma: "~υ~- like ποιεω";
    stem imperfect: "~υ~- like ποιεω";
    stem future_ind_act_1_sg: "~υ~ησ- like ποιεω";
    stem pass_: "~υ~ηθησ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~υ~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~υ~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~υ~ησ- like ποιεω";
    stem pass: "~υ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~υ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~υ~η- like ποιεω";
    stem perfect_ind_mid_2_sg: "~υ~ησ- like βουλευω";
    stem pluperfect_act: "~υ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~υ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_3: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Βᾰρβᾰροομαι: 1 word (βᾰρβᾰροομαι). Like Μᾰστῐγοω, except in 62 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("βᾰρβᾰροομαι", 1, "~ᾰ~ᾰροομ~ι", like Μᾰστῐγοω;
    stem aorist_ind_pass_1_sg: "~α~~ρωθητον- like ποιεω";
    stem pass: "~α~~ρωθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~εβα~~ρω- like βᾰρβᾰροομαι";
    ind_act_1: "~ᾰ~ᾰροομ~ι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: _, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: derived, _, _;
    subj_mid_2: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: _, _, derived;
    subj_pass_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, _, derived;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    perfect_ind_mid_2: "~εβα~~ρωσαι", "~εβα~~ρωσθον", _;
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: "~εβα~~ρωσο", _, "~εβα~~ρωσθε";
    perfect_imperative_mid_3: _, _, "~εβα~~ρωσθων";
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Εκῑᾰθον: 1 word (εκῑᾰθον). Like Ἐφᾰγον, except in 24 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 pl, aorist_ind_act_3 sg, aorist_ind_act_3 pl, ….
    conjugation!("εκῑᾰθον", 1, "ε~ον", like Ἐφᾰγον;
    ind_act_1: "ε~ον", _, _;
    aorist_ind_act_1: "ε~ον", _, "ε~ομεν";
    aorist_ind_act_2: _, _, "ε~ετε";
    aorist_ind_act_3: "ε~ε|ε~εν", _, "ε~ον";
    aorist_subj_act_1: "α~ω", _, _;
    aorist_subj_act_2: "α~ῃς", "α~ητον", _;
    aorist_subj_act_3: "α~ῃ", _, "α~ωσῐ|α~ωσῐν";
    aorist_opt_act_1: "α~οιμῐ", _, "α~οιμεν";
    aorist_opt_act_2: "α~οις", "α~οιτον", "α~οιτε";
    aorist_opt_act_3: "α~οι", "α~οιτην", "α~οιεν";
    aorist_imperative_act_2: "α~ε", "α~ετον", _;
    aorist_imperative_act_3: _, _, "α~οντων";
    infinitive_aor: "α~ειν", _, _;
    participle_aor: "α~ων", _, _;
    ),
    // Αμειβομαι: 1 word (αμειβομαι). Like Πεπνῡμαι, except in 24 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_mid_1 sg, ….
    conjugation!("αμειβομαι", 1, "α~βομαι", like Πεπνῡμαι;
    stem pass: "~φθ- like ἀρῐθμεω";
    ind_act_1: "α~βομαι", _, _;
    ind_mid_1: "ἀ~βομαι", _, "ἀ~βομεθᾰ";
    ind_mid_2: "ἀ~βῃ|ἀ~βει", "ἀ~βεσθον", _;
    subj_mid_1: "ἀ~βωμαι", _, _;
    subj_mid_2: "ἀ~βῃ", "ἀ~βησθον", _;
    opt_mid_1: "ἀ~βοιμην", _, "ἀ~βοιμεθᾰ";
    opt_mid_2: "ἀ~βοιο", _, "ἀ~βοισθε";
    opt_mid_3: "ἀ~βοιτο", "ἀ~βοισθην", "ἀ~βοιντο";
    present_imperative_mid_2: "ἀ~βου", _, "ἀ~βεσθε";
    present_imperative_mid_3: _, _, "ἀ~βεσθων";
    future_ind_mid_1: "ἀ~ψομαι", _, _;
    future_ind_mid_2: "ἀ~ψῃ|ἀ~ψει", "ἀ~ψεσθον", _;
    future_opt_mid_1: "ἀ~ψοιμην", _, "ἀ~ψοιμεθᾰ";
    aorist_ind_pass_2: _, "η~φθητον", _;
    ),
    // Ῐζᾰνω: 1 word (ῐζᾰνω). Like Πῠρσαινω, except in 68 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ῐζᾰνω", 1, "ῐ~ω", like Πῠρσαινω;
    ind_act_1: "ἱ~ω", _, "ἱ~ομεν";
    ind_act_2: "ἱ~εις", "ἱ~ετον", _;
    ind_act_3: "ἱ~ει", _, "ἱ~ουσῐ|ἱ~ουσῐν";
    ind_mid_1: "ἱ~ομαι", _, "ἱ~ομεθᾰ";
    ind_mid_2: "ἱ~ῃ|ἱ~ει", _, _;
    ind_mid_3: _, "ἱ~εσθον", _;
    ind_pass_2: _, "ἱ~εσθον", "ἱ~εσθε";
    ind_pass_3: "ἱ~εται", "ἱ~εσθον", "ἱ~ονται";
    subj_act_1: _, _, "ἱ~ωμεν";
    subj_act_2: "ἱ~ῃς", _, _;
    subj_act_3: "ἱ~ῃ", "ἱ~ητον", "ἱ~ωσῐ|ἱ~ωσῐν";
    subj_mid_1: "ἱ~ωμαι", _, _;
    subj_mid_2: _, "ἱ~ησθον", _;
    subj_pass_1: _, _, "ἱ~ωμεθᾰ";
    subj_pass_2: _, _, "ἱ~ησθε";
    subj_pass_3: "ἱ~ηται", _, "ἱ~ωνται";
    opt_act_1: "ἱ~οιμῐ", _, "ἱ~οιμεν";
    opt_act_2: "ἱ~οις", "ἱ~οιτον", _;
    opt_act_3: "ἱ~οι", "ἱ~οιτην", _;
    opt_mid_1: "ἱ~οιμην", _, "ἱ~οιμεθᾰ";
    opt_mid_2: "ἱ~οιο", _, "ἱ~οισθε";
    opt_mid_3: "ἱ~οιτο", "ἱ~οισθην", "ἱ~οιντο";
    opt_pass_2: _, "ἱ~οισθον", _;
    present_imperative_act_2: "ἱ~ε", _, "ἱ~ετε";
    present_imperative_act_3: _, _, "ἱ~οντων";
    present_imperative_mid_2: "ἱ~ου", "ἱ~εσθον", "ἱ~εσθε";
    present_imperative_mid_3: _, _, "ἱ~εσθων";
    present_imperative_pass_2: _, "ἱ~εσθον", "ἱ~εσθε";
    present_imperative_pass_3: "ἱ~εσθω", "ἱ~εσθων", "ἱ~εσθων";
    imperfect_act_1: "ἱ~ον", _, _;
    imperfect_act_2: "ἱ~ες", _, "ἱ~ετε";
    imperfect_act_3: "ἱ~ε|ἱ~εν", _, _;
    imperfect_mid_1: "ἱ~ομην", _, "ἱ~ομεθᾰ";
    imperfect_mid_2: "ἱ~ου", _, _;
    imperfect_mid_3: "ἱ~ετο", _, "ἱ~οντο";
    imperfect_pass_2: _, "ἱ~εσθον", "ἱ~εσθε";
    imperfect_pass_3: _, "ἱ~εσθην", _;
    infinitive_pres: "ἱ~ειν", _, "ἱ~εσθαι";
    participle_pres: "ἱ~ων", _, "ἱ~ομενος";
    ),
    // Δειδῐᾰ: 1 word (δειδῐᾰ). Like Κεκᾰδον, except in 9 cells: ind_act_1 sg, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, ….
    conjugation!("δειδῐᾰ", 1, "~~δῐᾰ", like Κεκᾰδον;
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_subj_act_1_sg: "~~σ- like ποιεω";
    stem perfect_ind_act_1_sg: "~δο~κ- like ἀναιρεω";
    ind_act_1: "~~δῐᾰ", _, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Λανθανομαι: 1 word (λανθανομαι). Like Μᾰστῐγοω, except in 20 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_1 sg, subj_mid_2 sg, ….
    conjugation!("λανθανομαι", 1, "~α~α~ομαι", like Μᾰστῐγοω;
    stem lemma: "~ᾰ~ᾰ~- like βουλευω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, _, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Τρᾰπω: 1 word (τρᾰπω). Like Εἰμῐ, except in 6 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_3 du, future_ind_mid_3 du.
    conjugation!("τρᾰπω", 1, "~ᾰπω", like Εἰμῐ;
    stem future_ind_act_1_sg: "~αψ- like τρᾰπω";
    ind_act_1: "~ᾰπω", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
];
