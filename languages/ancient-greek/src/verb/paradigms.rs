//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~εω`, `ποιεω`: the stem and `εω`). A stem in two pieces (`~~πω`, `πεμπω`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `%`
//! is the first letter of the stem piece after it (reduplication: `%ε~ημαι`, of
//! `ποιεω`), as the copy laws in `laws.rs` change it. A `ˇ` ends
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
    /// Like `ποιεω`: 190 words.
    Ποιεω,
    /// Like `μελλω`: 186 words.
    Μελλω,
    /// Like `βουλευω`: 134 words.
    Βουλευω,
    /// Like `ἀξῐοω`: 78 words.
    Ἀξῐοω,
    /// Like `χρημᾰτῐζω`: 70 words.
    Χρημᾰτῐζω,
    /// Like `λεγομαι`: 60 words.
    Λεγομαι,
    /// Like `σκοπεω`: 60 words.
    Σκοπεω,
    /// Like `φοιτᾰω`: 54 words.
    Φοιτᾰω,
    /// Like `δῐκᾰζω`: 41 words.
    Δῐκᾰζω,
    /// Like `τᾰσσω`: 40 words.
    Τᾰσσω,
    /// Like `ψηφῐζω`: 30 words.
    Ψηφῐζω,
    /// Like `φᾰντᾰζω`: 28 words.
    Φᾰντᾰζω,
    /// Like `ληγω`: 27 words.
    Ληγω,
    /// Like `στᾰζω`: 25 words.
    Στᾰζω,
    /// Like `ποικιλλω`: 21 words.
    Ποικιλλω,
    /// Like `νῑκαω`: 21 words.
    Νῑκαω,
    /// Like `κᾰτηχεω`: 20 words.
    Κᾰτηχεω,
    /// Like `χᾰλεπτω`: 19 words.
    Χᾰλεπτω,
    /// Like `ἐξηγεομαι`: 19 words.
    Ἐξηγεομαι,
    /// Like `πεμπω`: 19 words.
    Πεμπω,
    /// Like `πειρᾰζω`: 17 words.
    Πειρᾰζω,
    /// Like `θωᾰω`: 16 words.
    Θωᾰω,
    /// Like `μνημονευω`: 16 words.
    Μνημονευω,
    /// Like `πορσῡνω`: 16 words.
    Πορσῡνω,
    /// Like `λογῐζομαι`: 15 words.
    Λογῐζομαι,
    /// Like `πᾰρῐστημῐ`: 15 words.
    Πᾰρῐστημῐ,
    /// Like `μηκᾰομαι`: 15 words.
    Μηκᾰομαι,
    /// Like `πρεσβευω`: 15 words.
    Πρεσβευω,
    /// Like `αἰθω`: 14 words.
    Αἰθω,
    /// Like `ψῑλοω`: 13 words.
    Ψῑλοω,
    /// Like `δῐοικεω`: 12 words.
    Δῐοικεω,
    /// Like `ζωννῡμῐ`: 12 words.
    Ζωννῡμῐ,
    /// Like `ἐπᾰϊω`: 12 words.
    Ἐπᾰϊω,
    /// Like `βᾰδιζω`: 12 words.
    Βᾰδιζω,
    /// Like `πῠρσαινω`: 11 words.
    Πῠρσαινω,
    /// Like `σαινω`: 11 words.
    Σαινω,
    /// Like `ὑπᾰγω`: 11 words.
    Ὑπᾰγω,
    /// Like `δαμνημῐ`: 11 words.
    Δαμνημῐ,
    /// Like `δῐωκω`: 11 words.
    Δῐωκω,
    /// Like `σφᾰλλω`: 11 words.
    Σφᾰλλω,
    /// Like `ἀλῠω`: 11 words.
    Ἀλῠω,
    /// Like `ζευγνῡμῐ`: 10 words.
    Ζευγνῡμῐ,
    /// Like `ὁμᾰρτεω`: 10 words.
    Ὁμᾰρτεω,
    /// Like `χεω`: 10 words.
    Χεω,
    /// Like `ἀφῑημῐ`: 10 words.
    Ἀφῑημῐ,
    /// Like `τειρω`: 10 words.
    Τειρω,
    /// Like `σπευδω`: 10 words.
    Σπευδω,
    /// Like `εὐφραινω`: 10 words.
    Εὐφραινω,
    /// Like `σειω`: 10 words.
    Σειω,
    /// Like `νεμω`: 10 words.
    Νεμω,
    /// Like `στραγγᾰλοομαι`: 9 words.
    Στραγγᾰλοομαι,
    /// Like `ζωγρᾰφεω`: 9 words.
    Ζωγρᾰφεω,
    /// Like `ἐξερχομαι`: 9 words.
    Ἐξερχομαι,
    /// Like `δαινῡμῐ`: 9 words.
    Δαινῡμῐ,
    /// Like `σῑνομαι`: 9 words.
    Σῑνομαι,
    /// Like `λῡω`: 9 words.
    Λῡω,
    /// Like `τελεω`: 9 words.
    Τελεω,
    /// Like `βουλομαι`: 9 words.
    Βουλομαι,
    /// Like `κᾰθιδρῡω`: 8 words.
    Κᾰθιδρῡω,
    /// Like `πλᾰσσω`: 8 words.
    Πλᾰσσω,
    /// Like `μαχομαι`: 8 words.
    Μαχομαι,
    /// Like `λλῡμῐ`: 8 words.
    Λλῡμῐ,
    /// Like `εἰρω`: 8 words.
    Εἰρω,
    /// Like `σκᾰνδᾰλῐζω`: 7 words.
    Σκᾰνδᾰλῐζω,
    /// Like `σοφῐζω`: 7 words.
    Σοφῐζω,
    /// Like `ἀπειπον`: 7 words.
    Ἀπειπον,
    /// Like `λᾰγοθηρεω`: 7 words.
    Λᾰγοθηρεω,
    /// Like `βαινω`: 7 words.
    Βαινω,
    /// Like `ἡκω`: 7 words.
    Ἡκω,
    /// Like `τελλω`: 7 words.
    Τελλω,
    /// Like `φειδομαι`: 7 words.
    Φειδομαι,
    /// Like `ποιμαινω`: 7 words.
    Ποιμαινω,
    /// Like `ἐπεξειμι`: 6 words.
    Ἐπεξειμι,
    /// Like `πᾰρεχω`: 6 words.
    Πᾰρεχω,
    /// Like `θηραω`: 6 words.
    Θηραω,
    /// Like `ρρῑπτω`: 6 words.
    Ρρῑπτω,
    /// Like `ξῠλλᾰμβᾰνω`: 6 words.
    Ξῠλλᾰμβᾰνω,
    /// Like `περιειμι`: 6 words.
    Περιειμι,
    /// Like `ἀποκωλῡω`: 6 words.
    Ἀποκωλῡω,
    /// Like `ἐνᾰττῐκῐζω`: 6 words.
    Ἐνᾰττῐκῐζω,
    /// Like `βῐᾰζομαι`: 6 words.
    Βῐᾰζομαι,
    /// Like `πληττω`: 6 words.
    Πληττω,
    /// Like `χραω`: 5 words.
    Χραω,
    /// Like `πρεπω`: 5 words.
    Πρεπω,
    /// Like `μᾰρτῠρεω`: 5 words.
    Μᾰρτῠρεω,
    /// Like `ἐγγῐζω`: 5 words.
    Ἐγγῐζω,
    /// Like `ἀναιρεω`: 5 words.
    Ἀναιρεω,
    /// Like `σῠνοικῐζω`: 5 words.
    Σῠνοικῐζω,
    /// Like `θρῠπτω`: 5 words.
    Θρῠπτω,
    /// Like `μετᾰλαμβᾰνω`: 5 words.
    Μετᾰλαμβᾰνω,
    /// Like `μᾰρνᾰμαι`: 5 words.
    Μᾰρνᾰμαι,
    /// Like `μετερχομαι`: 5 words.
    Μετερχομαι,
    /// Like `ἐξᾰκολουθεω`: 5 words.
    Ἐξᾰκολουθεω,
    /// Like `περαινω`: 5 words.
    Περαινω,
    /// Like `ἐκκᾰλεω`: 5 words.
    Ἐκκᾰλεω,
    /// Like `κοπτω`: 5 words.
    Κοπτω,
    /// Like `λειβω`: 5 words.
    Λειβω,
    /// Like `ἐρωτᾰω`: 5 words.
    Ἐρωτᾰω,
    /// Like `κρουω`: 5 words.
    Κρουω,
    /// Like `ἀπαιτεω`: 5 words.
    Ἀπαιτεω,
    /// Like `κηδευω`: 5 words.
    Κηδευω,
    /// Like `θλαω`: 4 words.
    Θλαω,
    /// Like `μηκᾰομαι`: 4 words.
    Μηκᾰομαι2,
    /// Like `ἐπᾰγγελλω`: 4 words.
    Ἐπᾰγγελλω,
    /// Like `προφερω`: 4 words.
    Προφερω,
    /// Like `περῐτρεχω`: 4 words.
    Περῐτρεχω,
    /// Like `γελᾰω`: 4 words.
    Γελᾰω,
    /// Like `νεκραγωγεω`: 4 words.
    Νεκραγωγεω,
    /// Like `ἀνᾰπτω`: 4 words.
    Ἀνᾰπτω,
    /// Like `πειρᾰω`: 4 words.
    Πειρᾰω,
    /// Like `πᾰρᾰλλᾰσσω`: 4 words.
    Πᾰρᾰλλᾰσσω,
    /// Like `πᾰροξῡνω`: 4 words.
    Πᾰροξῡνω,
    /// Like `ἐλᾰσσοω`: 4 words.
    Ἐλᾰσσοω,
    /// Like `πᾰρᾰγῐγνομαι`: 4 words.
    Πᾰρᾰγῐγνομαι,
    /// Like `κυκλοω`: 4 words.
    Κυκλοω,
    /// Like `ψᾱω`: 4 words.
    Ψᾱω,
    /// Like `ἐπαιρω`: 4 words.
    Ἐπαιρω,
    /// Like `βᾰθῠνω`: 4 words.
    Βᾰθῠνω,
    /// Like `ἐξορκῐζω`: 4 words.
    Ἐξορκῐζω,
    /// Like `ὑπᾰνᾰχωρεω`: 4 words.
    Ὑπᾰνᾰχωρεω,
    /// Like `στεινω`: 4 words.
    Στεινω,
    /// Like `προβαλλω`: 4 words.
    Προβαλλω,
    /// Like `φῡρω`: 4 words.
    Φῡρω,
    /// Like `δηλεομαι`: 4 words.
    Δηλεομαι,
    /// Like `φρᾰζω`: 3 words.
    Φρᾰζω,
    /// Like `ἐργω`: 3 words.
    Ἐργω,
    /// Like `εὐλαβεομαι`: 3 words.
    Εὐλαβεομαι,
    /// Like `ἱζω`: 3 words.
    Ἱζω,
    /// Like `γρᾰφω`: 3 words.
    Γρᾰφω,
    /// Like `ἡγεομαι`: 3 words.
    Ἡγεομαι,
    /// Like `πῑαινω`: 3 words.
    Πῑαινω,
    /// Like `ἀνᾰζω`: 3 words.
    Ἀνᾰζω,
    /// Like `πλᾰναω`: 3 words.
    Πλᾰναω,
    /// Like `ἐπῐτῐθημῐ`: 3 words.
    Ἐπῐτῐθημῐ,
    /// Like `κῠβισταω`: 3 words.
    Κῠβισταω,
    /// Like `φλῡω`: 3 words.
    Φλῡω,
    /// Like `ἐπευχομαι`: 3 words.
    Ἐπευχομαι,
    /// Like `κᾰθελκω`: 3 words.
    Κᾰθελκω,
    /// Like `θλῑβω`: 3 words.
    Θλῑβω,
    /// Like `κᾰτεχω`: 3 words.
    Κᾰτεχω,
    /// Like `σῠνιστημῐ`: 3 words.
    Σῠνιστημῐ,
    /// Like `ἰαινω`: 3 words.
    Ἰαινω,
    /// Like `ἀφῐστημῐ`: 3 words.
    Ἀφῐστημῐ,
    /// Like `δρᾰσσομαι`: 3 words.
    Δρᾰσσομαι,
    /// Like `πᾰρᾰκᾰλεω`: 3 words.
    Πᾰρᾰκᾰλεω,
    /// Like `ἐξαιρω`: 3 words.
    Ἐξαιρω,
    /// Like `ἀντᾰνᾰλῡω`: 3 words.
    Ἀντᾰνᾰλῡω,
    /// Like `ἁμᾰρτᾰνω`: 3 words.
    Ἁμᾰρτᾰνω,
    /// Like `κολᾰπτω`: 3 words.
    Κολᾰπτω,
    /// Like `ἀντῐκᾰθῐστημῐ`: 3 words.
    Ἀντῐκᾰθῐστημῐ,
    /// Like `ἀντελπῐζω`: 3 words.
    Ἀντελπῐζω,
    /// Like `σῠναιρεω`: 3 words.
    Σῠναιρεω,
    /// Like `σταθμαω`: 3 words.
    Σταθμαω,
    /// Like `κνᾰω`: 3 words.
    Κνᾰω,
    /// Like `τρωγλοδῠτεω`: 3 words.
    Τρωγλοδῠτεω,
    /// Like `ρρεω`: 3 words.
    Ρρεω,
    /// Like `σσῳζω`: 3 words.
    Σσῳζω,
    /// Like `ρρηγνῡμῐ`: 3 words.
    Ρρηγνῡμῐ,
    /// Like `θρεομαι`: 3 words.
    Θρεομαι,
    /// Like `κηρῡσσω`: 3 words.
    Κηρῡσσω,
    /// Like `σειρεω`: 3 words.
    Σειρεω,
    /// Like `φᾰρμᾰσσω`: 2 words.
    Φᾰρμᾰσσω,
    /// Like `θερᾰπευω`: 2 words.
    Θερᾰπευω,
    /// Like `ἐκφερω`: 2 words.
    Ἐκφερω,
    /// Like `ἐφᾰγον`: 2 words.
    Ἐφᾰγον,
    /// Like `εἰδον`: 2 words.
    Εἰδον,
    /// Like `πτᾰρνῠμαι`: 2 words.
    Πτᾰρνῠμαι,
    /// Like `ξυμπολεμεω`: 2 words.
    Ξυμπολεμεω,
    /// Like `κᾰτακειμαι`: 2 words.
    Κᾰτακειμαι,
    /// Like `ξῠνοιδᾰ`: 2 words.
    Ξῠνοιδᾰ,
    /// Like `συγκειμαι`: 2 words.
    Συγκειμαι,
    /// Like `κορινθιαζομαι`: 2 words.
    Κορινθιαζομαι,
    /// Like `στεφανοω`: 2 words.
    Στεφανοω,
    /// Like `συνεπομαι`: 2 words.
    Συνεπομαι,
    /// Like `λαλαγεω`: 2 words.
    Λαλαγεω,
    /// Like `ξυνναυμᾰχεω`: 2 words.
    Ξυνναυμᾰχεω,
    /// Like `μετᾰκᾰλεω`: 2 words.
    Μετᾰκᾰλεω,
    /// Like `επῐλῡω`: 2 words.
    Επῐλῡω,
    /// Like `ερεω`: 2 words.
    Ερεω,
    /// Like `στερεω`: 1 word.
    Στερεω,
    /// Like `ἀθῡρω`: 1 word.
    Ἀθῡρω,
    /// Like `ὀμνῠω`: 1 word.
    Ὀμνῠω,
    /// Like `αἰσθᾰνομαι`: 1 word.
    Αἰσθᾰνομαι,
    /// Like `τρυπαω`: 1 word.
    Τρυπαω,
    /// Like `μειδᾰω`: 1 word.
    Μειδᾰω,
    /// Like `ἀνᾰχρονῐζομαι`: 1 word.
    Ἀνᾰχρονῐζομαι,
    /// Like `σῠμμᾰχομαι`: 1 word.
    Σῠμμᾰχομαι,
    /// Like `κᾰθημαι`: 1 word.
    Κᾰθημαι,
    /// Like `ἐπῐκᾰλεω`: 1 word.
    Ἐπῐκᾰλεω,
    /// Like `χρη`: 1 word.
    Χρη,
    /// Like `ἠλθον`: 1 word.
    Ἠλθον,
    /// Like `ἀρνυμαι`: 1 word.
    Ἀρνυμαι,
    /// Like `ἐπεφνον`: 1 word.
    Ἐπεφνον,
    /// Like `μετεκῑᾰθον`: 1 word.
    Μετεκῑᾰθον,
    /// Like `πεπνῡμαι`: 1 word.
    Πεπνῡμαι,
    /// Like `περνημῐ`: 1 word.
    Περνημῐ,
    /// Like `ἐπῐστᾰμαι`: 1 word.
    Ἐπῐστᾰμαι,
    /// Like `ἀπαυραω`: 1 word.
    Ἀπαυραω,
    /// Like `προκειμαι`: 1 word.
    Προκειμαι,
    /// Like `ἐπῐπειθομαι`: 1 word.
    Ἐπῐπειθομαι,
    /// Like `ἐπισευω`: 1 word.
    Ἐπισευω,
    /// Like `δειμᾰτοω`: 1 word.
    Δειμᾰτοω,
    /// Like `κορυσσω`: 1 word.
    Κορυσσω,
    /// Like `κεκᾰδον`: 1 word.
    Κεκᾰδον,
    /// Like `κᾰτᾰκλαω`: 1 word.
    Κᾰτᾰκλαω,
    /// Like `ἀγωνιζομαι`: 1 word.
    Ἀγωνιζομαι,
    /// Like `ἀπιστεω`: 1 word.
    Ἀπιστεω,
    /// Like `χᾰριζω`: 1 word.
    Χᾰριζω,
    /// Like `διαφορεω`: 1 word.
    Διαφορεω,
    /// Like `τελεθω`: 1 word.
    Τελεθω,
    /// Like `δῐᾰσευομαι`: 1 word.
    Δῐᾰσευομαι,
    /// Like `φθιω`: 1 word.
    Φθιω,
    /// Like `οικειοομαι`: 1 word.
    Οικειοομαι,
    /// Like `συγκᾰκουργεω`: 1 word.
    Συγκᾰκουργεω,
    /// Like `ἀποστατεω`: 1 word.
    Ἀποστατεω,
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
    /// Like `ἀντιπαρατασσομαι`: 1 word.
    Ἀντιπαρατασσομαι,
    /// Like `ἐπᾰνερχομαι`: 1 word.
    Ἐπᾰνερχομαι,
    /// Like `ἐπισκεπτομαι`: 1 word.
    Ἐπισκεπτομαι,
    /// Like `κολυμβαω`: 1 word.
    Κολυμβαω,
    /// Like `δῐκειν`: 1 word.
    Δῐκειν,
    /// Like `ὑπονοεω`: 1 word.
    Ὑπονοεω,
    /// Like `ἀντᾰγωνιζομαι`: 1 word.
    Ἀντᾰγωνιζομαι,
    /// Like `διπλᾰσῐοομαι`: 1 word.
    Διπλᾰσῐοομαι,
    /// Like `ἐξικνεομαι`: 1 word.
    Ἐξικνεομαι,
    /// Like `καταπετροω`: 1 word.
    Καταπετροω,
    /// Like `λαλαχευομαι`: 1 word.
    Λαλαχευομαι,
    /// Like `μικρογρᾰφεω`: 1 word.
    Μικρογρᾰφεω,
    /// Like `λῐνοστᾰτεω`: 1 word.
    Λῐνοστᾰτεω,
    /// Like `ἀδησᾰ`: 1 word.
    Ἀδησᾰ,
    /// Like `ὑποκοριζομαι`: 1 word.
    Ὑποκοριζομαι,
    /// Like `ἰχᾰνᾰω`: 1 word.
    Ἰχᾰνᾰω,
    /// Like `ᾰντᾰποκρῑνομαι`: 1 word.
    Ᾰντᾰποκρῑνομαι,
    /// Like `ὑπεκτιθεμαι`: 1 word.
    Ὑπεκτιθεμαι,
    /// Like `μᾰστῐγοω`: 1 word.
    Μᾰστῐγοω,
    /// Like `βᾰρβᾰροομαι`: 1 word.
    Βᾰρβᾰροομαι,
    /// Like `ἐπιμιμνησκομαι`: 1 word.
    Ἐπιμιμνησκομαι,
    /// Like `εργεω`: 1 word.
    Εργεω,
    /// Like `ᾰνθρωπεω`: 1 word.
    Ᾰνθρωπεω,
    /// Like `εισκᾰτοικεω`: 1 word.
    Εισκᾰτοικεω,
    /// Like `εκπλεω`: 1 word.
    Εκπλεω,
    /// Like `δειδῐᾰ`: 1 word.
    Δειδῐᾰ,
    /// Like `λανθανομαι`: 1 word.
    Λανθανομαι,
    /// Like `τρᾰπω`: 1 word.
    Τρᾰπω,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 282] = [
        Conjugation::Ποιεω,
        Conjugation::Μελλω,
        Conjugation::Βουλευω,
        Conjugation::Ἀξῐοω,
        Conjugation::Χρημᾰτῐζω,
        Conjugation::Λεγομαι,
        Conjugation::Σκοπεω,
        Conjugation::Φοιτᾰω,
        Conjugation::Δῐκᾰζω,
        Conjugation::Τᾰσσω,
        Conjugation::Ψηφῐζω,
        Conjugation::Φᾰντᾰζω,
        Conjugation::Ληγω,
        Conjugation::Στᾰζω,
        Conjugation::Ποικιλλω,
        Conjugation::Νῑκαω,
        Conjugation::Κᾰτηχεω,
        Conjugation::Χᾰλεπτω,
        Conjugation::Ἐξηγεομαι,
        Conjugation::Πεμπω,
        Conjugation::Πειρᾰζω,
        Conjugation::Θωᾰω,
        Conjugation::Μνημονευω,
        Conjugation::Πορσῡνω,
        Conjugation::Λογῐζομαι,
        Conjugation::Πᾰρῐστημῐ,
        Conjugation::Μηκᾰομαι,
        Conjugation::Πρεσβευω,
        Conjugation::Αἰθω,
        Conjugation::Ψῑλοω,
        Conjugation::Δῐοικεω,
        Conjugation::Ζωννῡμῐ,
        Conjugation::Ἐπᾰϊω,
        Conjugation::Βᾰδιζω,
        Conjugation::Πῠρσαινω,
        Conjugation::Σαινω,
        Conjugation::Ὑπᾰγω,
        Conjugation::Δαμνημῐ,
        Conjugation::Δῐωκω,
        Conjugation::Σφᾰλλω,
        Conjugation::Ἀλῠω,
        Conjugation::Ζευγνῡμῐ,
        Conjugation::Ὁμᾰρτεω,
        Conjugation::Χεω,
        Conjugation::Ἀφῑημῐ,
        Conjugation::Τειρω,
        Conjugation::Σπευδω,
        Conjugation::Εὐφραινω,
        Conjugation::Σειω,
        Conjugation::Νεμω,
        Conjugation::Στραγγᾰλοομαι,
        Conjugation::Ζωγρᾰφεω,
        Conjugation::Ἐξερχομαι,
        Conjugation::Δαινῡμῐ,
        Conjugation::Σῑνομαι,
        Conjugation::Λῡω,
        Conjugation::Τελεω,
        Conjugation::Βουλομαι,
        Conjugation::Κᾰθιδρῡω,
        Conjugation::Πλᾰσσω,
        Conjugation::Μαχομαι,
        Conjugation::Λλῡμῐ,
        Conjugation::Εἰρω,
        Conjugation::Σκᾰνδᾰλῐζω,
        Conjugation::Σοφῐζω,
        Conjugation::Ἀπειπον,
        Conjugation::Λᾰγοθηρεω,
        Conjugation::Βαινω,
        Conjugation::Ἡκω,
        Conjugation::Τελλω,
        Conjugation::Φειδομαι,
        Conjugation::Ποιμαινω,
        Conjugation::Ἐπεξειμι,
        Conjugation::Πᾰρεχω,
        Conjugation::Θηραω,
        Conjugation::Ρρῑπτω,
        Conjugation::Ξῠλλᾰμβᾰνω,
        Conjugation::Περιειμι,
        Conjugation::Ἀποκωλῡω,
        Conjugation::Ἐνᾰττῐκῐζω,
        Conjugation::Βῐᾰζομαι,
        Conjugation::Πληττω,
        Conjugation::Χραω,
        Conjugation::Πρεπω,
        Conjugation::Μᾰρτῠρεω,
        Conjugation::Ἐγγῐζω,
        Conjugation::Ἀναιρεω,
        Conjugation::Σῠνοικῐζω,
        Conjugation::Θρῠπτω,
        Conjugation::Μετᾰλαμβᾰνω,
        Conjugation::Μᾰρνᾰμαι,
        Conjugation::Μετερχομαι,
        Conjugation::Ἐξᾰκολουθεω,
        Conjugation::Περαινω,
        Conjugation::Ἐκκᾰλεω,
        Conjugation::Κοπτω,
        Conjugation::Λειβω,
        Conjugation::Ἐρωτᾰω,
        Conjugation::Κρουω,
        Conjugation::Ἀπαιτεω,
        Conjugation::Κηδευω,
        Conjugation::Θλαω,
        Conjugation::Μηκᾰομαι2,
        Conjugation::Ἐπᾰγγελλω,
        Conjugation::Προφερω,
        Conjugation::Περῐτρεχω,
        Conjugation::Γελᾰω,
        Conjugation::Νεκραγωγεω,
        Conjugation::Ἀνᾰπτω,
        Conjugation::Πειρᾰω,
        Conjugation::Πᾰρᾰλλᾰσσω,
        Conjugation::Πᾰροξῡνω,
        Conjugation::Ἐλᾰσσοω,
        Conjugation::Πᾰρᾰγῐγνομαι,
        Conjugation::Κυκλοω,
        Conjugation::Ψᾱω,
        Conjugation::Ἐπαιρω,
        Conjugation::Βᾰθῠνω,
        Conjugation::Ἐξορκῐζω,
        Conjugation::Ὑπᾰνᾰχωρεω,
        Conjugation::Στεινω,
        Conjugation::Προβαλλω,
        Conjugation::Φῡρω,
        Conjugation::Δηλεομαι,
        Conjugation::Φρᾰζω,
        Conjugation::Ἐργω,
        Conjugation::Εὐλαβεομαι,
        Conjugation::Ἱζω,
        Conjugation::Γρᾰφω,
        Conjugation::Ἡγεομαι,
        Conjugation::Πῑαινω,
        Conjugation::Ἀνᾰζω,
        Conjugation::Πλᾰναω,
        Conjugation::Ἐπῐτῐθημῐ,
        Conjugation::Κῠβισταω,
        Conjugation::Φλῡω,
        Conjugation::Ἐπευχομαι,
        Conjugation::Κᾰθελκω,
        Conjugation::Θλῑβω,
        Conjugation::Κᾰτεχω,
        Conjugation::Σῠνιστημῐ,
        Conjugation::Ἰαινω,
        Conjugation::Ἀφῐστημῐ,
        Conjugation::Δρᾰσσομαι,
        Conjugation::Πᾰρᾰκᾰλεω,
        Conjugation::Ἐξαιρω,
        Conjugation::Ἀντᾰνᾰλῡω,
        Conjugation::Ἁμᾰρτᾰνω,
        Conjugation::Κολᾰπτω,
        Conjugation::Ἀντῐκᾰθῐστημῐ,
        Conjugation::Ἀντελπῐζω,
        Conjugation::Σῠναιρεω,
        Conjugation::Σταθμαω,
        Conjugation::Κνᾰω,
        Conjugation::Τρωγλοδῠτεω,
        Conjugation::Ρρεω,
        Conjugation::Σσῳζω,
        Conjugation::Ρρηγνῡμῐ,
        Conjugation::Θρεομαι,
        Conjugation::Κηρῡσσω,
        Conjugation::Σειρεω,
        Conjugation::Φᾰρμᾰσσω,
        Conjugation::Θερᾰπευω,
        Conjugation::Ἐκφερω,
        Conjugation::Ἐφᾰγον,
        Conjugation::Εἰδον,
        Conjugation::Πτᾰρνῠμαι,
        Conjugation::Ξυμπολεμεω,
        Conjugation::Κᾰτακειμαι,
        Conjugation::Ξῠνοιδᾰ,
        Conjugation::Συγκειμαι,
        Conjugation::Κορινθιαζομαι,
        Conjugation::Στεφανοω,
        Conjugation::Συνεπομαι,
        Conjugation::Λαλαγεω,
        Conjugation::Ξυνναυμᾰχεω,
        Conjugation::Μετᾰκᾰλεω,
        Conjugation::Επῐλῡω,
        Conjugation::Ερεω,
        Conjugation::Στερεω,
        Conjugation::Ἀθῡρω,
        Conjugation::Ὀμνῠω,
        Conjugation::Αἰσθᾰνομαι,
        Conjugation::Τρυπαω,
        Conjugation::Μειδᾰω,
        Conjugation::Ἀνᾰχρονῐζομαι,
        Conjugation::Σῠμμᾰχομαι,
        Conjugation::Κᾰθημαι,
        Conjugation::Ἐπῐκᾰλεω,
        Conjugation::Χρη,
        Conjugation::Ἠλθον,
        Conjugation::Ἀρνυμαι,
        Conjugation::Ἐπεφνον,
        Conjugation::Μετεκῑᾰθον,
        Conjugation::Πεπνῡμαι,
        Conjugation::Περνημῐ,
        Conjugation::Ἐπῐστᾰμαι,
        Conjugation::Ἀπαυραω,
        Conjugation::Προκειμαι,
        Conjugation::Ἐπῐπειθομαι,
        Conjugation::Ἐπισευω,
        Conjugation::Δειμᾰτοω,
        Conjugation::Κορυσσω,
        Conjugation::Κεκᾰδον,
        Conjugation::Κᾰτᾰκλαω,
        Conjugation::Ἀγωνιζομαι,
        Conjugation::Ἀπιστεω,
        Conjugation::Χᾰριζω,
        Conjugation::Διαφορεω,
        Conjugation::Τελεθω,
        Conjugation::Δῐᾰσευομαι,
        Conjugation::Φθιω,
        Conjugation::Οικειοομαι,
        Conjugation::Συγκᾰκουργεω,
        Conjugation::Ἀποστατεω,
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
        Conjugation::Ἀντιπαρατασσομαι,
        Conjugation::Ἐπᾰνερχομαι,
        Conjugation::Ἐπισκεπτομαι,
        Conjugation::Κολυμβαω,
        Conjugation::Δῐκειν,
        Conjugation::Ὑπονοεω,
        Conjugation::Ἀντᾰγωνιζομαι,
        Conjugation::Διπλᾰσῐοομαι,
        Conjugation::Ἐξικνεομαι,
        Conjugation::Καταπετροω,
        Conjugation::Λαλαχευομαι,
        Conjugation::Μικρογρᾰφεω,
        Conjugation::Λῐνοστᾰτεω,
        Conjugation::Ἀδησᾰ,
        Conjugation::Ὑποκοριζομαι,
        Conjugation::Ἰχᾰνᾰω,
        Conjugation::Ᾰντᾰποκρῑνομαι,
        Conjugation::Ὑπεκτιθεμαι,
        Conjugation::Μᾰστῐγοω,
        Conjugation::Βᾰρβᾰροομαι,
        Conjugation::Ἐπιμιμνησκομαι,
        Conjugation::Εργεω,
        Conjugation::Ᾰνθρωπεω,
        Conjugation::Εισκᾰτοικεω,
        Conjugation::Εκπλεω,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 282] = [
    // Ποιεω: 190 words (φοβεω, βλασφημεω, γᾰμεω, μῑσεω, διακονεω, ποιεω).
    conjugation!("ποιεω", 190, "~εω";
    stem lemma: "~- like ποιεω";
    stem imperfect: "~- like ποιεω";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem pass_: "~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ποιεω";
    stem pass: "~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ηκ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~η- like ποιεω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "%ε~ημαι", _, _;
    perfect_ind_mid_3: "%ε~ηται", derived, _;
    perfect_ind_pass_1: _, _, "%ε~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "%ε~ημένοι ὦμεν";
    perfect_subj_mid_2: "%ε~ημένος ᾖς", "%ε~ημένω ἦτον", "%ε~ημένοι ἦτε";
    perfect_subj_mid_3: "%ε~ημένος ᾖ", _, "%ε~ημένοι ὦσῐ|%ε~ημένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~ημένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~ημένος εἴην", _, "%ε~ημένοι εἴημεν";
    perfect_opt_mid_2: "%ε~ημένος εἴης", "%ε~ημένω εἴητον", "%ε~ημένοι εἴητε";
    perfect_opt_mid_3: "%ε~ημένος εἴη", "%ε~ημένω εἰήτην", "%ε~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~ησομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~ησεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ησομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ησῃ", "%ε~ησεσθον", "%ε~ησεσθε";
    future_perfect_ind_pass_3: "%ε~ησεται", "%ε~ησεσθον", "%ε~ησονται";
    future_perfect_opt_pass_1: "%ε~ησοιμην", _, "%ε~ησοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~ησοιο", "%ε~ησοισθον", "%ε~ησοισθε";
    future_perfect_opt_pass_3: "%ε~ησοιτο", "%ε~ησοισθην", "%ε~ησοιντο";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "%ε~ησεσθαι";
    participle_perf: _, _, "%ε~ημενος";
    participle_futp: _, _, "%ε~ησομενος";
    ),
    // Μελλω: 186 words (θελω, τῠγχᾰνω, δῐδᾰσκω, πῑνω, εὑρῐσκω, πληθω). Like Ποιεω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("μελλω", 186, "~ω", like Ποιεω;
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
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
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
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    future_perfect_ind_pass_1: derived, _, _;
    ),
    // Βουλευω: 134 words (θερᾰπευω, ψῡχω, ἀρχω, πῐστευω, τρωγω, νηστευω). Like Μελλω, except in 84 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βουλευω", 134, "~ω", like Μελλω;
    stem lemma: "~- like βουλευω";
    stem imperfect: "~- like βουλευω";
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pass_: "~θησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~θην- like ποιεω";
    stem aorist_subj_act_1_sg: "~σ- like ποιεω";
    stem pass: "~θ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like βουλευω";
    stem perfect_ind_mid_2_sg: "~- like ποιεω";
    stem pluperfect_act: "~κειν- like ποιεω";
    stem pluperfect: "~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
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
    // Ἀξῐοω: 78 words (ὁμοιοω, μορφοω, ζηλοω, ναρκοω, κοινοω, ἀλλοιοω). Like Βουλευω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀξῐοω", 78, "~οω", like Βουλευω;
    stem lemma: "~- like γῡροω";
    stem imperfect: "~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ωσ- like γῡροω";
    stem pass_: "~ωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ωθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ωσ- like ποιεω";
    stem pass: "~ωθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ωκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ω- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ω- like ποιεω";
    stem pluperfect_act: "~ωκειν- like ποιεω";
    stem pluperfect: "~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Χρημᾰτῐζω: 70 words (κᾰθᾰρῐζω, βᾰσᾰνῐζω, κᾰπνῐζω, φενᾱκῐζω, γεμῐζω, σῐζω). Like Βουλευω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("χρημᾰτῐζω", 70, "~ζω", like Βουλευω;
    stem lemma: "~ζ- like βουλευω";
    stem imperfect: "~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~- like χρημᾰτῐζω";
    stem pass_: "~σθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~σθην- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~σ- like χρημᾰτῐζω";
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~δᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Λεγομαι: 60 words (ἐρχομαι, γεινομαι, γῐγνομαι, δεχομαι, δερκομαι, μεμφομαι). Like Βουλευω, except in 84 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("λεγομαι", 60, "~ομαι", like Βουλευω;
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~σ- like ἑπομαι";
    ind_act_1: "~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_2: "~ῃ", _, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_2: "~ῃ", _, _;
    subj_pass_2: "~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Σκοπεω: 60 words (ἀγᾰθοποιεω, εὐχᾰρῐστεω, ἀγνοεω, ἀντλεω, φλεω, ἠθεω). Like Ποιεω, except in 52 cells: perfect_ind_act_3 du, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, ….
    conjugation!("σκοπεω", 60, "~εω", like Ποιεω;
    stem perfect_ind_act_1_sg: "~ηκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~η- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~η- like σκοπεω";
    stem pluperfect_act: "~ηκ- like σκοπεω";
    stem pluperfect: "~η- like σκοπεω";
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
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
    // Φοιτᾰω: 54 words (ἀγᾰπᾰω, γεννᾰω, κῠβερνᾰω, γλᾰγᾰω, σῑγᾰω, κᾰκκᾰω). Like Μελλω, except in 32 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φοιτᾰω", 54, "~ᾰω", like Μελλω;
    stem lemma: "~- like φοιτᾰω";
    stem imperfect: "~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Δῐκᾰζω: 41 words (πυρρᾰζω, βᾰπτῐζω, δᾰμαζω, γογγῠζω, ἐξῠπνῐζω, δοκιμᾰζω). Like Χρημᾰτῐζω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δῐκᾰζω", 41, "~ζω", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    perfect_ind_act_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, _, "%ε~σμένοι ὦσῐ";
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    future_perfect_ind_mid_1: "%ε~σομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~σεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~σομεθᾰ";
    future_perfect_ind_pass_2: "%ε~σῃ", "%ε~σεσθον", "%ε~σεσθε";
    future_perfect_ind_pass_3: "%ε~σεται", "%ε~σεσθον", "%ε~σονται";
    future_perfect_opt_pass_1: "%ε~σοιμην", _, "%ε~σοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~σοιο", "%ε~σοισθον", "%ε~σοισθε";
    future_perfect_opt_pass_3: "%ε~σοιτο", "%ε~σοισθην", "%ε~σοιντο";
    infinitive_futp: _, _, "%ε~σεσθαι";
    participle_futp: _, _, "%ε~σομενος";
    ),
    // Τᾰσσω: 40 words (ἀμᾰρῠσσω, ἀϊσσω, πλησσω, τᾰσσω, μᾰσσω, φῠλᾰσσω). Like Βουλευω, except in 72 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τᾰσσω", 40, "~σσω", like Βουλευω;
    stem lemma: "~σσ- like βουλευω";
    stem imperfect: "~σσ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem pass_: "~χθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~χθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~χθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like ἐχω";
    stem pluperfect_act: "~χειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_mid_1: "ἐ%ε~γμην", _, _;
    pluperfect_mid_2: "ἐ%ε~ξο", "ἐ%ε~χθον", _;
    pluperfect_mid_3: "ἐ%ε~κτο", _, "ἐ%ε~γᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~γμεθᾰ";
    pluperfect_pass_2: _, _, "ἐ%ε~χθε";
    pluperfect_pass_3: _, "ἐ%ε~χθην", _;
    infinitive_perf: _, "%ε~χθαι", _;
    participle_perf: _, _, "%ε~γμενος";
    ),
    // Ψηφῐζω: 30 words (γνωρῐζω, ψηφῐζω, ὁρῐζω, ἁγῐζω, ἁγνῐζω, σχηματῐζω). Like Χρημᾰτῐζω, except in 36 cells: perfect_ind_act_3 du, perfect_ind_mid_2 sg, perfect_ind_mid_2 du, perfect_ind_mid_3 pl, perfect_ind_pass_1 sg, perfect_ind_pass_2 pl, ….
    conjugation!("ψηφῐζω", 30, "~ζω", like Χρημᾰτῐζω;
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~σ- like σκοπεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like ψηφῐζω";
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "ἐ~σαι", "ἐ~σθον", _;
    perfect_ind_mid_3: _, _, "ἐ~δᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "ἐ~σθε";
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἐ~σο", _, "ἐ~σθε";
    perfect_imperative_mid_3: _, _, "ἐ~σθων";
    perfect_imperative_pass_2: _, _, "ἐ~σθε";
    perfect_imperative_pass_3: "ἐ~σθω", "ἐ~σθων", "ἐ~σθων";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ἐ~σθαι", _;
    ),
    // Φᾰντᾰζω: 28 words (σχῐζω, ὀνομᾰζω, σχεδῐᾰζω, ἁρμοζω, κτῐζω, σπιζω). Like Ψηφῐζω, except in 4 cells: future_ind_act_3 du, future_ind_mid_3 du, future_opt_act_2 pl, future_opt_act_3 pl.
    conjugation!("φᾰντᾰζω", 28, "~ζω", like Ψηφῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    ),
    // Ληγω: 27 words (ἀγω, λεγω, φευγω, δῐᾰλεγω, φλεγω, ἀμελγω). Like Τᾰσσω, except in 56 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ληγω", 27, "~γω", like Τᾰσσω;
    stem lemma: "~γ- like βᾰπτῐζω";
    stem imperfect: "~γ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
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
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    ),
    // Στᾰζω: 25 words (βᾰζω, ἁρπᾰζω, ἐλελῐζω, εὐᾱζω, κρᾱζω, στῐζω). Like Ληγω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("στᾰζω", 25, "~ζω", like Ληγω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~- like στηρῐζω";
    stem perfect_ind_mid_2_sg: "~- like στηρῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Ποικιλλω: 21 words (ὑω, εὑω, ἐλπω, ἐρδω, περικλειω, ἑλκῠω). Like Βουλευω, except in 83 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ποικιλλω", 21, "~ω", like Βουλευω;
    stem lemma: "~- like ἐχω";
    stem imperfect: "~- like ἐλπω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem pass_: "~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~σ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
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
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Νῑκαω: 21 words (νῑκαω, λικμαω, ὀργαω, κρεμαω, μελεταω, κομαω). Like Φοιτᾰω, except in 30 cells: future_ind_act_3 du, future_ind_mid_3 du, pluperfect_act_1 sg, pluperfect_mid_1 sg, pluperfect_mid_2 sg, pluperfect_mid_2 du, ….
    conjugation!("νῑκαω", 21, "~αω", like Φοιτᾰω;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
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
    // Κᾰτηχεω: 20 words (εὐλογεω, κᾰτηχεω, εὐδοκεω, ὀλιγαρχεω, μοναρχεω, χραισμεω). Like Σκοπεω, except in 38 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_act_3 du, ….
    conjugation!("κᾰτηχεω", 20, "~εω", like Σκοπεω;
    stem imperfect: "~- like εὐλογεω";
    stem aorist_ind_act_1_sg: "~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ηθην- like ἐλπω";
    stem perfect_ind_act_1_sg: "~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η- like εὐλογεω";
    stem pluperfect_act: "~ηκ- like εὐλογεω";
    stem pluperfect: "~η- like εὐλογεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Χᾰλεπτω: 19 words (κρῠπτω, κᾰμπτω, ἁπτω, κῠπτω, θᾰπτω, ἀποκαλυπτω). Like Βουλευω, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("χᾰλεπτω", 19, "~πτω", like Βουλευω;
    stem lemma: "~πτ- like βᾰπτῐζω";
    stem imperfect: "~πτ- like ἐχω";
    stem future_ind_act_1_sg: "~ψ- like ἐχω";
    stem pass_: "~φθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~φ- like ἐχω";
    stem pluperfect_act: "~φειν- like ποιεω";
    stem pluperfect: "~- like ἁπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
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
    perfect_ind_act_3: _, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~φομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~φεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~φομεθᾰ";
    future_perfect_ind_pass_2: "%ε~φῃ", "%ε~φεσθον", "%ε~φεσθε";
    future_perfect_ind_pass_3: "%ε~φεται", "%ε~φεσθον", "%ε~φονται";
    future_perfect_opt_pass_1: "%ε~φοιμην", _, "%ε~φοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~φοιο", "%ε~φοισθον", "%ε~φοισθε";
    future_perfect_opt_pass_3: "%ε~φοιτο", "%ε~φοισθην", "%ε~φοιντο";
    infinitive_futp: _, _, "%ε~φεσθαι";
    participle_futp: _, _, "%ε~φομενος";
    ),
    // Ἐξηγεομαι: 19 words (ὀρχεομαι, ἀρνεομαι, ἱκνεομαι, ἐξηγεομαι, ἐπεξηγεομαι, ἀφῐκνεομαι). Like Ποιεω, except in 103 cells: ind_act_3 pl, ind_pass_2 sg, subj_act_3 pl, opt_act_1 sg, opt_act_1 pl, opt_act_2 sg, ….
    conjugation!("ἐξηγεομαι", 19, "~εομαι", like Ποιεω;
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ἑπομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~η- like βουλευω";
    ind_act_3: _, _, "~ουσῐ";
    ind_pass_2: "~ει", _, _;
    subj_act_3: _, _, "~ωσῐ";
    opt_act_1: "~οιην", _, "~οιμεν";
    opt_act_2: "~οιης", "~οιτον", "~οιτε";
    opt_act_3: "~οιη", "~οιτην", "~οιεν";
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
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
    // Πεμπω: 19 words (λᾰμπω, βλεπω, ἐρειπω, λειπω, ἑρπω, πεμπω).
    conjugation!("πεμπω", 19, "~~πω";
    stem lemma: "~~π- like βᾰπτῐζω";
    stem imperfect: "~~π- like ἐχω";
    stem future_ind_act_1_sg: "~~ψ- like ἐχω";
    stem pass_: "~~φθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~~φθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~~ψ- like ἐχω";
    stem pass: "~~φθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~πο~φ- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "%ε~~μαι", _, _;
    perfect_ind_mid_2: "%ε~~ψαι", "%ε~~φθον", _;
    perfect_ind_mid_3: "%ε~~πται", _, "%ε~~πᾰται";
    perfect_ind_pass_1: _, _, "%ε~~μεθᾰ";
    perfect_ind_pass_2: _, _, "%ε~~φθε";
    perfect_subj_mid_1: _, _, "%ε~~μένοι ὦμεν";
    perfect_subj_mid_2: "%ε~~μένος ᾖς", "%ε~~μένω ἦτον", "%ε~~μένοι ἦτε";
    perfect_subj_mid_3: "%ε~~μένος ᾖ", _, "%ε~~μένοι ὦσῐ";
    perfect_subj_pass_1: "%ε~~μένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~~μένος εἴην", _, "%ε~~μένοι εἴημεν";
    perfect_opt_mid_2: "%ε~~μένος εἴης", "%ε~~μένω εἴητον", "%ε~~μένοι εἴητε";
    perfect_opt_mid_3: "%ε~~μένος εἴη", "%ε~~μένω εἰήτην", "%ε~~μένοι εἴησᾰν";
    perfect_imperative_mid_2: "%ε~~ψο", _, "%ε~~φθε";
    perfect_imperative_mid_3: _, _, "%ε~~φθων";
    perfect_imperative_pass_2: _, _, "%ε~~φθε";
    perfect_imperative_pass_3: "%ε~~φθω", "%ε~~φθων", "%ε~~φθων";
    pluperfect_act_1: "ἐ~πο~φειν", _, _;
    pluperfect_mid_1: "ἐ%ε~~μην", _, _;
    pluperfect_mid_2: "ἐ%ε~~ψο", "ἐ%ε~~φθον", _;
    pluperfect_mid_3: "ἐ%ε~~πτο", _, "ἐ%ε~~πᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~~μεθᾰ";
    pluperfect_pass_2: _, _, "ἐ%ε~~φθε";
    pluperfect_pass_3: _, "ἐ%ε~~φθην", _;
    infinitive_perf: _, "%ε~~φθαι", _;
    participle_perf: _, _, "%ε~~μενος";
    ),
    // Πειρᾰζω: 17 words (πᾰρουσῐᾰζω, πλεονᾰζω, θειᾰζω, γυμνᾰζω, πειρᾰζω, πλησῐᾰζω). Like Χρημᾰτῐζω, except in 9 cells: future_ind_act_3 du, future_ind_mid_3 du, future_opt_act_2 pl, future_opt_act_3 pl, pluperfect_pass_1 sg, pluperfect_pass_2 sg, ….
    conjugation!("πειρᾰζω", 17, "~ζω", like Χρημᾰτῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like ψηφῐζω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Θωᾰω: 16 words (πεπτω, τᾰττω, ἀλεγω, ϝερρω, φᾱρω, θωαδδω). Like Λεγομαι, except in 98 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("θωᾰω", 16, "~ω", like Λεγομαι;
    stem imperfect: "~- like ἐχω";
    ind_act_1: "~ω", _, "~ομεν";
    ind_act_2: "~εις", "~ετον", _;
    ind_act_3: "~ει", _, "~ουσῐ|~ουσῐν";
    ind_mid_2: "~εαι", _, _;
    subj_act_1: "~ω", _, "~ωμεν";
    subj_act_2: "~ῃς", _, _;
    subj_act_3: "~ῃ", "~ητον", "~ωσῐ|~ωσῐν";
    subj_mid_2: "~ηαι", _, _;
    subj_pass_2: "~ηαι", _, _;
    opt_act_1: "~οιμῐ", _, "~οιμεν";
    opt_act_2: "~οις", "~οιτον", "~οιτε";
    opt_act_3: "~οι", "~οιτην", "~οιεν";
    present_imperative_act_2: "~ε", _, "~ετε";
    present_imperative_act_3: _, _, "~οντων";
    present_imperative_mid_2: "~εο", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_1: derived, _, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_pres: "~ειν", _, _;
    infinitive_perf: _, derived, _;
    participle_pres: "~ων", _, _;
    participle_aor: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Μνημονευω: 16 words (στεφω, ἀροω, ἀρτῡω, μνημονευω, πταιω, ἀγορευω). Like Βουλευω, except in 34 cells: perfect_ind_act_3 du, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, ….
    conjugation!("μνημονευω", 16, "~ω", like Βουλευω;
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~- like σκοπεω";
    stem pluperfect: "~- like σκοπεω";
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Πορσῡνω: 16 words (πληθῡνω, ἀμῡνω, ἰθῡνω, εὐθῡνω, αἰσχῡνω, πλῡνω). Like Ληγω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πορσῡνω", 16, "~ῡνω", like Ληγω;
    stem lemma: "~ῡν- like βουλευω";
    stem imperfect: "~ῡν- like βουλευω";
    stem future_ind_act_1_sg: "~ῠν- like χρημᾰτῐζω";
    stem pass_: "~ῠνθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῡν- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῡνθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡν- like ἐχω";
    stem pass: "~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῠγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠ- like πορσῡνω";
    stem perfect_ind_mid_2_sg: "~ῠν- like πορσῡνω";
    stem pluperfect_act: "~ῠγκειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_mid_1: "ἐ%ε~ῠσμην", _, _;
    pluperfect_mid_2: "ἐ%ε~ῠνσο", "ἐ%ε~ῠνθον", _;
    pluperfect_mid_3: "ἐ%ε~ῠντο", _, "ἐ%ε~ῠνᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~ῠσμεθᾰ";
    pluperfect_pass_2: _, _, "ἐ%ε~ῠνθε";
    pluperfect_pass_3: _, "ἐ%ε~ῠνθην", _;
    infinitive_perf: _, _, derived;
    ),
    // Λογῐζομαι: 15 words (λογῐζομαι, χᾰρῐζομαι, δῐᾰγωνῐζομαι, ἁζομαι, λῐᾰζομαι, πλειστηρῐζομαι). Like Χρημᾰτῐζω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λογῐζομαι", 15, "~ζομαι", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like βουλευω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    ),
    // Πᾰρῐστημῐ: 15 words (ἐξῐστημῐ, ἐπεντῐθημῐ, τῐθημῐ, πᾰρῐστημῐ, ἀνῐστημῐ, κᾰθῐστημῐ). Like Πεμπω, except in 140 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("πᾰρῐστημῐ", 15, "~ῐ~ημῐ", like Πεμπω;
    stem imperfect: "~ῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass_: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ε~ᾰθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass: "~ᾰ~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ε~ᾰκ- like πεμπω";
    stem perfect_ind_mid_2_sg: "~ε~ᾰ- like εὐλογεω";
    stem pluperfect: "~ε~ᾰ- like εὐλογεω";
    ind_act_1: "~ῐ~ημῐ", _, "~ῐ~ᾰμεν";
    ind_act_2: "~ῐ~ης", "~ῐ~ᾰτον", _;
    ind_act_3: "~ῐ~ησῐ|~ῐ~ησῐν", _, "~ῐ~ᾱσῐ|~ῐ~ᾱσῐν";
    ind_mid_1: "~ῐ~ᾰμαι", _, "~ῐ~ᾰμεθᾰ";
    ind_mid_2: "~ῐ~ᾰσαι", _, _;
    ind_mid_3: _, "~ῐ~ᾰσθον", _;
    ind_pass_2: _, "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    ind_pass_3: "~ῐ~ᾰται", "~ῐ~ᾰσθον", "~ῐ~ᾰνται";
    subj_act_1: "~ῐ~ω", _, "~ῐ~ωμεν";
    subj_act_2: "~ῐ~ῃς", _, _;
    subj_act_3: "~ῐ~ῃ", "~ῐ~ητον", "~ῐ~ωσῐ|~ῐ~ωσῐν";
    subj_mid_1: _, _, "~ῐ~ωμεθᾰ";
    subj_mid_2: _, "~ῐ~ησθον", _;
    subj_mid_3: "~ῐ~ηται", _, "~ῐ~ωνται";
    subj_pass_1: "~ῐ~ωμαι", _, _;
    subj_pass_2: _, _, "~ῐ~ησθε";
    opt_act_1: "~ῐ~αιην", _, "~ῐ~αιμεν|~ῐ~αιημεν";
    opt_act_2: "~ῐ~αιης", "~ῐ~αιτον|~ῐ~αιητον", "~ῐ~αιτε|~ῐ~αιητε";
    opt_act_3: "~ῐ~αιη", "~ῐ~αιτην|~ῐ~αιητην", "~ῐ~αιεν|~ῐ~αιησᾰν";
    opt_mid_1: "~ῐ~αιμην", _, "~ῐ~αιμεθᾰ";
    opt_mid_2: "~ῐ~αιο", "~ῐ~αισθον", "~ῐ~αισθε";
    opt_mid_3: "~ῐ~αιτο", "~ῐ~αισθην", "~ῐ~αιντο";
    present_imperative_act_2: "~ῐ~η", _, "~ῐ~ᾰτε";
    present_imperative_act_3: _, _, "~ῐ~ᾰντων";
    present_imperative_mid_2: "~ῐ~ᾰσο|~ῐ~ω", "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    present_imperative_mid_3: _, _, "~ῐ~ᾰσθων";
    present_imperative_pass_2: _, "~ῐ~ᾰσθον", "~ῐ~ᾰσθε";
    present_imperative_pass_3: "~ῐ~ᾰσθω", "~ῐ~ᾰσθων", "~ῐ~ᾰσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "~ε~ᾰμαι", _, _;
    perfect_ind_mid_3: "~ε~ᾰται", derived, _;
    perfect_ind_pass_1: _, _, "~ε~ᾰμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "~ε~ᾰμένοι ὦμεν";
    perfect_subj_mid_2: "~ε~ᾰμένος ᾖς", "~ε~ᾰμένω ἦτον", "~ε~ᾰμένοι ἦτε";
    perfect_subj_mid_3: "~ε~ᾰμένος ᾖ", _, "~ε~ᾰμένοι ὦσῐ";
    perfect_subj_pass_1: "~ε~ᾰμένος ὦ", _, _;
    perfect_opt_mid_1: "~ε~ᾰμένος εἴην", _, "~ε~ᾰμένοι εἴημεν";
    perfect_opt_mid_2: "~ε~ᾰμένος εἴης", "~ε~ᾰμένω εἴητον", "~ε~ᾰμένοι εἴητε";
    perfect_opt_mid_3: "~ε~ᾰμένος εἴη", "~ε~ᾰμένω εἰήτην", "~ε~ᾰμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ε~ᾰκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_act_1: "~ε~ηξω", _, "~ε~ηξομεν";
    future_perfect_ind_act_2: "~ε~ηξεις", "~ε~ηξετον", "~ε~ηξετε";
    future_perfect_ind_act_3: "~ε~ηξει", _, "~ε~ηξουσῐ";
    future_perfect_ind_mid_1: "~ε~ηξομαι", _, _;
    future_perfect_ind_mid_3: _, "~ε~ηξεσθον", _;
    future_perfect_ind_pass_1: _, _, "~ε~ηξομεθᾰ";
    future_perfect_ind_pass_2: "~ε~ηξῃ", "~ε~ηξεσθον", "~ε~ηξεσθε";
    future_perfect_ind_pass_3: "~ε~ηξεται", "~ε~ηξεσθον", "~ε~ηξονται";
    future_perfect_opt_act_1: "~ε~ηξοιμῐ", _, "~ε~ηξοιμεν";
    future_perfect_opt_act_2: "~ε~ηξοις", "~ε~ηξοιτον", "~ε~ηξοιτε";
    future_perfect_opt_act_3: "~ε~ηξοι", "~ε~ηξοιτην", "~ε~ηξοιεν";
    future_perfect_opt_pass_1: "~ε~ηξοιμην", _, "~ε~ηξοιμεθᾰ";
    future_perfect_opt_pass_2: "~ε~ηξοιο", "~ε~ηξοισθον", "~ε~ηξοισθε";
    future_perfect_opt_pass_3: "~ε~ηξοιτο", "~ε~ηξοισθην", "~ε~ηξοιντο";
    infinitive_pres: "~ῐ~ᾰναι", _, "~ῐ~ᾰσθαι";
    infinitive_perf: _, _, derived;
    infinitive_futp: "~ε~ηξειν", _, "~ε~ηξεσθαι";
    participle_pres: "~ῐ~ᾱς", _, "~ῐ~ᾰμενος";
    participle_perf: _, _, "~ε~ᾰμενος";
    participle_futp: "~ε~ηξων", _, "~ε~ηξομενος";
    ),
    // Μηκᾰομαι: 15 words (μναομαι, καυχᾰομαι, ἀραομαι, χρᾰομαι, κτᾰομαι, μᾰσαομαι). Like Νῑκαω, except in 93 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μηκᾰομαι", 15, "~αομαι", like Νῑκαω;
    stem pass_: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἑπομαι";
    ind_act_1: "~αομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~ᾳ", _, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~ᾳ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_3: "~ᾱσθω", _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_2: _, "ἐ~ᾱσθον", _;
    imperfect_pass_2: _, derived, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Πρεσβευω: 15 words (παυω, δρᾱω, χρῑω, ξῡω, ἰαυω, κλειω). Like Βουλευω.
    conjugation!("πρεσβευω", 15, "~ω", like Βουλευω;
    stem pass_: "~σθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~σθην- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    ),
    // Αἰθω: 14 words (πειθω, αἰθω, περθω, ληθω, κλωθω, μῐνῠθω). Like Πειρᾰζω, except in 80 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("αἰθω", 14, "~θω", like Πειρᾰζω;
    stem lemma: "~θ- like ἐχω";
    stem imperfect: "~θ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like βουλευω";
    stem pluperfect: "~σ- like πειθω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, _, "%ε~θᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_act_3: _, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ψῑλοω: 13 words (ἱδροω, φᾰνεροω, στενοω, σκοτοω, πτεροω, ὑπνοω). Like Ἀξῐοω, except in 35 cells: future_ind_act_3 du, future_ind_mid_3 du, perfect_ind_act_3 du, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, ….
    conjugation!("ψῑλοω", 13, "~οω", like Ἀξῐοω;
    stem future_ind_act_1_sg: "~ωσ- like ποιεω";
    stem pass_: "~ωθησ- like ποιεω";
    stem pass: "~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ωκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~ω- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~ω- like σκοπεω";
    stem pluperfect_act: "~ωκ- like σκοπεω";
    stem pluperfect: "~ω- like σκοπεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Δῐοικεω: 12 words (δῐοικοδομεω, ἐνοικεω, προσοικεω, κᾰτοικοφθορεω, κατοικονομεω, κᾰτοικοδομεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δῐοικεω", 12, "~οι~εω", like Πεμπω;
    stem lemma: "~οι~- like ποιεω";
    stem imperfect: "~ῳ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~οι~ησ- like ποιεω";
    stem pass_: "~οι~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῳ~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῳ~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~οι~ησ- like ποιεω";
    stem pass: "~οι~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῳ~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῳ~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῳ~η- like εὐλογεω";
    stem pluperfect_act: "~ῳ~ηκ- like εὐλογεω";
    stem pluperfect: "~ῳ~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ζωννῡμῐ: 12 words (ῥωννῡμῐ, ἑννῡμῐ, πετᾰννῡμῐ, σβεννῡμῐ, κερᾰννῡμῐ, ζωννῡμῐ). Like Μνημονευω, except in 69 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζωννῡμῐ", 12, "~ννῡμῐ", like Μνημονευω;
    stem lemma: "~νν- like σβεννῡμῐ";
    stem imperfect: "~νν- like σβεννῡμῐ";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem pass_: "~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~σθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like σβεννῡμῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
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
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_act_3: _, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    ),
    // Ἐπᾰϊω: 12 words (ὑπᾰρχω, ὑπᾰκουω, δῐᾰνῠω, ἐξᾰρχω, ἐξᾰρτῡω, ἀπᾰρεσκω). Like Πεμπω, except in 72 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπᾰϊω", 12, "~ᾰ~ω", like Πεμπω;
    stem lemma: "~ᾰ~- like βουλευω";
    stem imperfect: "~η~- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~σ- like ἐχω";
    stem pass_: "~ᾰ~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~η~σ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~η~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~σ- like ποιεω";
    stem pass: "~ᾰ~σθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~η~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~η~σ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "~η~σαι", "~η~σθον", _;
    perfect_ind_mid_3: _, _, "~η~τᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "~η~σθε";
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "~η~σο", _, "~η~σθε";
    perfect_imperative_mid_3: _, _, "~η~σθων";
    perfect_imperative_pass_2: _, _, "~η~σθε";
    perfect_imperative_pass_3: "~η~σθω", "~η~σθων", "~η~σθων";
    pluperfect_act_1: "~η~κειν", _, _;
    pluperfect_mid_1: "~η~σμην", _, _;
    pluperfect_mid_2: "~η~σο", "~η~σθον", _;
    pluperfect_mid_3: "~η~στο", _, "~η~τᾰτο";
    pluperfect_pass_1: _, _, "~η~σμεθᾰ";
    pluperfect_pass_2: _, _, "~η~σθε";
    pluperfect_pass_3: _, "~η~σθην", _;
    infinitive_perf: _, "~η~σθαι", _;
    ),
    // Βᾰδιζω: 12 words (εὐαγγελιζω, βᾰδιζω, στρᾰβιζω, συντειχιζω, καθιζω, στιγματιζω). Like Πεμπω, except in 87 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βᾰδιζω", 12, "~~ζω", like Πεμπω;
    stem lemma: "~~ζ- like βουλευω";
    stem imperfect: "~~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~~- like χρημᾰτῐζω";
    stem pass_: "~~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~σθην- like ποιεω";
    stem pass: "~~σθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~σ- like βουλευω";
    stem pluperfect_act: "~~κειν- like ποιεω";
    stem pluperfect: "~~σ- like πειθω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    aorist_opt_act_2: "~~σειᾰς|~~σαις", _, _;
    aorist_opt_act_3: "~~σειε|~~σειεν|~~σαι", _, "~~σειᾰν|~~σαιεν";
    aorist_opt_mid_1: "~~σαιμην", _, _;
    aorist_imperative_act_2: "~~σον", _, "~~σᾰτε";
    aorist_imperative_act_3: _, _, "~~σᾰντων";
    aorist_imperative_mid_2: "~~σαι", "~~σᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~~σᾰσθων";
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "%ε~~σαι", "%ε~~σθον", _;
    perfect_ind_mid_3: _, _, "%ε~~σᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~~σθε";
    perfect_ind_pass_3: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑσα~", _, _;
    infinitive_perf: _, "%ε~ῑσθα~", _;
    participle_aor: "~~σᾱς", "~~σᾰμενος", _;
    ),
    // Πῠρσαινω: 11 words (ἐοικᾰ, κειμαι, δυναμαι, οἰδᾰ, δει, ἐτλην). Like Θωᾰω, except in 22 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πῠρσαινω", 11, "~", like Θωᾰω;
    stem lemma: "~- like βᾰπτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Σαινω: 11 words (φαινω, ξαινω, ὑφαινω, ὁρμαινω, χᾰλεπαινω, σαινω). Like Ληγω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σαινω", 11, "~αινω", like Ληγω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem imperfect: "~αιν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰν- like λογῐζομαι";
    stem pass_: "~ᾰνθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ην- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰνθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ην- like ἐχω";
    stem pass: "~ᾰνθ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἐ~ασμαι", _, _;
    perfect_ind_mid_2: "ἐ~ανσαι", "ἐ~ανθον", _;
    perfect_ind_mid_3: "ἐ~ανται", _, "ἐ~ανᾰται";
    perfect_ind_pass_1: _, _, "ἐ~ασμεθᾰ";
    perfect_ind_pass_2: _, _, "ἐ~ανθε";
    perfect_subj_mid_1: _, _, "ἐ~ασμένοι ὦμεν";
    perfect_subj_mid_2: "ἐ~ασμένος ᾖς", "ἐ~ασμένω ἦτον", "ἐ~ασμένοι ἦτε";
    perfect_subj_mid_3: "ἐ~ασμένος ᾖ", _, "ἐ~ασμένοι ὦσῐ";
    perfect_subj_pass_1: "ἐ~ασμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐ~ασμένος εἴην", _, "ἐ~ασμένοι εἴημεν";
    perfect_opt_mid_2: "ἐ~ασμένος εἴης", "ἐ~ασμένω εἴητον", "ἐ~ασμένοι εἴητε";
    perfect_opt_mid_3: "ἐ~ασμένος εἴη", "ἐ~ασμένω εἰήτην", "ἐ~ασμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐ~ανσο", _, "ἐ~ανθε";
    perfect_imperative_mid_3: _, _, "ἐ~ανθων";
    perfect_imperative_pass_2: _, _, "ἐ~ανθε";
    perfect_imperative_pass_3: "ἐ~ανθω", "ἐ~ανθων", "ἐ~ανθων";
    infinitive_perf: _, "ἐ~ᾱνθαι", _;
    participle_perf: _, _, "ἐ~ασμενος";
    ),
    // Ὑπᾰγω: 11 words (σῠνᾰγω, ἐξᾰγω, ὑπᾰγω, ἀνᾰγω, πᾰρᾰγω, ἐπᾰγω). Like Ληγω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ὑπᾰγω", 11, "~ᾰγω", like Ληγω;
    stem lemma: "~ᾰγ- like βουλευω";
    stem imperfect: "~ηγ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰξ- like ποιεω";
    stem pass_: "~ᾰχθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ηγᾰγ- like ἀνᾰγω";
    stem aorist_ind_pass_1_sg: "~ηχθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰγᾰγ- like ἀνᾰγω";
    stem pass: "~ᾰχθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ηχ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~η- like ἀνᾰγω";
    stem perfect_ind_mid_2_sg: "~η- like ἀνᾰγω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Δαμνημῐ: 11 words (ἱστημῐ, ἱημῐ, δαμνημῐ, πῐμπλημῐ, φημῐ, διατιθημῐ). Like Πῠρσαινω, except in 62 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("δαμνημῐ", 11, "~ημῐ", like Πῠρσαινω;
    ind_act_1: "~ημῐ", _, "~ᾰμεν";
    ind_act_2: "~ης", "~ᾰτον", _;
    ind_act_3: "~ησῐ", _, "~ᾱσῐ";
    ind_mid_1: "~ᾰμαι", _, "~ᾰμεθᾰ";
    ind_mid_2: "~ᾰσαι", _, _;
    ind_mid_3: _, "~ᾰσθον", _;
    ind_pass_2: _, "~ᾰσθον", "~ᾰσθε";
    ind_pass_3: "~ᾰται", "~ᾰσθον", "~ᾰνται";
    subj_act_3: _, _, "~ωσῐ|~ωσῐν";
    opt_act_1: "~αιην", _, "~αιμεν|~αιημεν";
    opt_act_2: "~αιης", "~αιτον|~αιητον", "~αιτε|~αιητε";
    opt_act_3: "~αιη", "~αιτην|~αιητην", "~αιεν|~αιησᾰν";
    opt_mid_1: "~αιμην", _, "~αιμεθᾰ";
    opt_mid_2: "~αιο", "~αισθον", "~αισθε";
    opt_mid_3: "~αιτο", "~αισθην", "~αιντο";
    present_imperative_act_2: "~η", _, "~ᾰτε";
    present_imperative_act_3: _, _, "~ᾰντων";
    present_imperative_mid_2: "~ᾰσο", "~ᾰσθον", "~ᾰσθε";
    present_imperative_mid_3: _, _, "~ᾰσθων";
    present_imperative_pass_2: _, "~ᾰσθον", "~ᾰσθε";
    present_imperative_pass_3: "~ᾰσθω", "~ᾰσθων", "~ᾰσθων";
    imperfect_act_1: "ἐ~ην", _, _;
    imperfect_act_2: "ἐ~ης", "ἐ~ᾰτον", "ἐ~ᾰτε";
    imperfect_act_3: "ἐ~η", _, "ἐ~ᾰσᾰν";
    imperfect_mid_1: "ἐ~ᾰμην", _, "ἐ~ᾰμεθᾰ";
    imperfect_mid_2: "ἐ~ᾰσο", _, _;
    imperfect_mid_3: "ἐ~ᾰτο", _, "ἐ~ᾰντο";
    imperfect_pass_2: _, "ἐ~ᾰσθον", "ἐ~ᾰσθε";
    imperfect_pass_3: _, "ἐ~ᾰσθην", _;
    infinitive_pres: "~ᾰναι", _, "~ᾰσθαι";
    participle_pres: "~ᾱς", _, "~ᾰμενος";
    ),
    // Δῐωκω: 11 words (βρῡκω, πεκω, πλεκω, τηκω, κᾰτᾰδῐωκω, δῐωκω). Like Τᾰσσω, except in 53 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δῐωκω", 11, "~κω", like Τᾰσσω;
    stem lemma: "~κ- like βᾰπτῐζω";
    stem imperfect: "~κ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~- like δῐωκω";
    stem pluperfect: "~- like δῐωκω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Σφᾰλλω: 11 words (βᾰλλω, θᾰλλω, πᾰλλω, βδᾰλλω, σφᾰλλω, ψᾰλλω). Like Πεμπω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σφᾰλλω", 11, "~ᾰ~λω", like Πεμπω;
    stem lemma: "~ᾰ~λ- like βουλευω";
    stem imperfect: "~ᾰ~λ- like βουλευω";
    stem future_ind_act_1_sg: "~ᾰ~- like λογῐζομαι";
    stem pass_: "~ᾰ~ησησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~η~- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ην- like ποιεω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~ᾰ~- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~ᾰ~κ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~ᾰ~- like σφᾰλλω";
    stem pluperfect: "~ᾰ~- like σφᾰλλω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἐ~ᾰ~κειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀλῠω: 11 words (φῠω, δεικνῠω, ἐνδῠω, κῠω, κωλῠω, ὀμνῠω). Like Ληγω, except in 99 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀλῠω", 11, "~ῠω", like Ληγω;
    stem imperfect: "~ῠ- like ἐχω";
    stem future_ind_act_1_sg: "~ῡσ- like ἐχω";
    stem pass_: "~ῡθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῡθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡσ- like φῠω";
    stem pass: "~ῡθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῡκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῡ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ῡ- like ποιεω";
    ind_act_1: "~ῠω", _, "~ῠομεν";
    ind_act_2: "~ῠεις", "~ῠετον", _;
    ind_act_3: "~ῠει", _, "~ῠουσῐ|~ῠουσῐν";
    ind_mid_1: "~ῠομαι", _, "~ῠομεθᾰ";
    ind_mid_2: "~ῠῃ|~ῠει", _, _;
    ind_mid_3: _, "~ῠεσθον", _;
    ind_pass_2: _, "~ῠεσθον", "~ῠεσθε";
    ind_pass_3: "~ῠεται", "~ῠεσθον", "~ῠονται";
    subj_act_1: "~ῠω", _, "~ῠωμεν";
    subj_act_2: "~ῠῃς", _, _;
    subj_act_3: "~ῠῃ", "~ῠητον", "~ῠωσῐ|~ῠωσῐν";
    subj_mid_1: "~ῠωμαι", _, "~ῠωμεθᾰ";
    subj_mid_2: _, "~ῠησθον", _;
    subj_mid_3: "~ῠηται", _, "~ῠωνται";
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, "~ῠησθε";
    opt_act_1: "~ῠοιμῐ", _, "~ῠοιμεν";
    opt_act_2: "~ῠοις", "~ῠοιτον", "~ῠοιτε";
    opt_act_3: "~ῠοι", "~ῠοιτην", "~ῠοιεν";
    opt_mid_1: "~ῠοιμην", _, "~ῠοιμεθᾰ";
    opt_mid_2: "~ῠοιο", "~ῠοισθον", "~ῠοισθε";
    opt_mid_3: "~ῠοιτο", "~ῠοισθην", "~ῠοιντο";
    present_imperative_act_2: "~ῠε", _, "~ῠετε";
    present_imperative_act_3: _, _, "~ῠοντων";
    present_imperative_mid_2: "~ῠου", "~ῠεσθον", "~ῠεσθε";
    present_imperative_mid_3: "~ῠεσθω", _, "~ῠεσθων";
    present_imperative_pass_2: _, "~ῠεσθον", "~ῠεσθε";
    present_imperative_pass_3: derived, "~ῠεσθων", "~ῠεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    infinitive_pres: "~ῠειν", _, "~ῠεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "~ῠων", _, "~ῠομενος";
    ),
    // Ζευγνῡμῐ: 10 words (πηγνῡμῐ, μῑγνῡμῐ, ζευγνῡμῐ, ἀνοιγνῡμῐ, οἰγνῡμῐ, ὀμοργνῡμῐ). Like Ληγω, except in 28 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζευγνῡμῐ", 10, "~γνῡμῐ", like Ληγω;
    stem lemma: "~γν- like σβεννῡμῐ";
    stem imperfect: "~γν- like σβεννῡμῐ";
    stem perfect_ind_act_1_sg: "~χ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
    ),
    // Ὁμᾰρτεω: 10 words (πωλεω, αἱρεω, ἀγραυλεω, αἰνεω, βῑνεω, ὑμνεω). Like Μελλω, except in 27 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ὁμᾰρτεω", 10, "~εω", like Μελλω;
    stem lemma: "~ε- like βᾰπτῐζω";
    stem imperfect: "~ε- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    ),
    // Χεω: 10 words (πνεω, θεω, πλεω, χεω, νεω, ἀγρεω). Like Πῠρσαινω, except in 76 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_3 du, ind_pass_2 du, ind_pass_2 pl, ….
    conjugation!("χεω", 10, "~ω", like Πῠρσαινω;
    stem future_ind_act_1_sg: "~υσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~υσθην- like ποιεω";
    stem pass: "~υσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~υκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~υσ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~υσ- like χεω";
    ind_act_2: "~ις", "~ιτον", _;
    ind_act_3: "~ι", _, _;
    ind_mid_3: _, "~ισθον", _;
    ind_pass_2: _, "~ισθον", "~ισθε";
    ind_pass_3: "~ιται", "~ισθον", _;
    present_imperative_act_2: "~ι", _, "~ιτε";
    present_imperative_mid_2: _, "~ισθον", "~ισθε";
    present_imperative_pass_2: _, "~ισθον", "~ισθε";
    present_imperative_pass_3: "~ισθω", "~ισθων", _;
    imperfect_act_2: "ἐ~ις", "ἐ~ιτον", "ἐ~ιτε";
    imperfect_act_3: "ἐ~ι", _, _;
    imperfect_mid_3: "ἐ~ιτο", _, _;
    imperfect_pass_2: _, "ἐ~ισθον", "ἐ~ισθε";
    imperfect_pass_3: _, "ἐ~ισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_act_1: "ἐ~υσᾰ", _, "ἐ~υσᾰμεν";
    aorist_ind_act_2: "ἐ~υσᾰς", "ἐ~υσᾰτον", _;
    aorist_ind_act_3: "ἐ~υσε", _, "ἐ~υσᾰν";
    aorist_subj_act_1: "~υσω", _, _;
    aorist_subj_act_2: "~υσῃς", "~υσητον", _;
    aorist_subj_act_3: "~υσῃ", _, _;
    aorist_opt_act_1: "~υσαιμῐ", _, "~υσαιμεν";
    aorist_opt_act_2: "~υσειᾰς", _, _;
    aorist_opt_act_3: "~υσειε", _, "~υσειᾰν";
    aorist_imperative_act_2: "~υσον", _, "~υσᾰτε";
    aorist_imperative_act_3: _, _, "~υσᾰντων";
    perfect_ind_act_3: _, derived, _;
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
    infinitive_aor: "~υσαι", _, _;
    infinitive_perf: _, _, derived;
    participle_aor: "~υσᾱς", _, _;
    ),
    // Ἀφῑημῐ: 10 words (ἀφῑημῐ, σῠνῑημῐ, ἐπᾰνῐημῐ, προϊημῐ, ἀνιημῐ, ξῠνῑημῐ). Like Νῑκαω, except in 124 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀφῑημῐ", 10, "~ῑημῐ", like Νῑκαω;
    stem imperfect: "~ῑ- like ἀφῑημῐ";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ηκ- like εὐλογεω";
    stem perfect_ind_act_1_sg: "~εικ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ει- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ει- like εὐλογεω";
    ind_act_1: "~ῑημῐ", _, "~ῑεμεν";
    ind_act_2: "~ῑης", "~ῑετον", _;
    ind_act_3: "~ῑησῐ|~ῑησῐν", _, "~ῑᾱσι|~ῑᾱσιν";
    ind_mid_1: "~ῑεμαι", _, "~ῑεμεθᾰ";
    ind_mid_2: "~ῑεσαι", _, _;
    ind_mid_3: _, "~ῑεσθον", _;
    ind_pass_2: _, "~ῑεσθον", "~ῑεσθε";
    ind_pass_3: "~ῑεται", "~ῑεσθον", "~ῑενται";
    subj_act_1: "~ῑω", _, "~ῑωμεν";
    subj_act_2: "~ῑῃς", _, _;
    subj_act_3: "~ῑῃ", "~ῑητον", "~ῑωσῐ|~ῑωσῐν";
    subj_mid_1: _, _, "~ῑωμεθᾰ";
    subj_mid_2: _, "~ῑησθον", _;
    subj_mid_3: "~ῑηται", _, "~ῑωνται";
    subj_pass_1: "~ῑωμαι", _, _;
    subj_pass_2: _, _, "~ῑησθε";
    opt_act_1: "~ῑειην", _, "~ῑειμεν|~ῑειημεν";
    opt_act_2: "~ῑειης", "~ῑειτον|~ῑειητον", "~ῑειτε|~ῑειητε";
    opt_act_3: "~ῑειη", "~ῑειτην|~ῑειητην", "~ῑειεν|~ῑειησᾰν";
    opt_mid_1: "~ῑειμην", _, "~ῑειμεθᾰ|~ῑοιμεθᾰ";
    opt_mid_2: "~ῑειο", "~ῑεισθον|~ῑοισθον", "~ῑεισθε|~ῑοισθε";
    opt_mid_3: "~ῑειτο|~ῑοιτο", "~ῑεισθην|~ῑοισθην", "~ῑειντο|~ῑοιντο";
    present_imperative_act_2: "~ῑει", _, "~ῑετε";
    present_imperative_act_3: _, _, "~ῑεντων";
    present_imperative_mid_2: "~ῑεσο|~ῑου", "~ῑεσθον", "~ῑεσθε";
    present_imperative_mid_3: _, _, "~ῑεσθων";
    present_imperative_pass_2: _, "~ῑεσθον", "~ῑεσθε";
    present_imperative_pass_3: "~ῑεσθω", "~ῑεσθων", "~ῑεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: "~ῃς", "~ητον", _;
    aorist_subj_act_3: "~ῃ", _, derived;
    aorist_subj_mid_1: _, _, "~ωμεθᾰ";
    aorist_subj_mid_2: _, "~ησθον", _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_act_1: "~ειην", _, "~ειμεν";
    aorist_opt_act_2: "~ειης", _, _;
    aorist_opt_act_3: "~ειη", _, "~ειεν";
    aorist_opt_mid_1: "~ειμην", _, _;
    aorist_imperative_act_2: "~ες", _, "~ετε";
    aorist_imperative_act_3: _, _, "~εντων";
    aorist_imperative_mid_2: "~ου", "~εσθον", _;
    aorist_imperative_mid_3: _, _, "~εσθων";
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    infinitive_pres: "~ῑεναι", _, "~ῑεσθαι";
    infinitive_aor: "~ειναι", _, _;
    infinitive_perf: _, _, derived;
    participle_pres: "~ῑεις", _, "~ῑεμενος";
    participle_aor: "~εις", "~εμενος", _;
    ),
    // Τειρω: 10 words (κειρω, πειρω, ἐγειρω, κτεινω, σπειρω, φθειρω). Like Σφᾰλλω, except in 32 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τειρω", 10, "~ει~ω", like Σφᾰλλω;
    stem lemma: "~ει~- like βουλευω";
    stem imperfect: "~ει~- like βουλευω";
    stem future_ind_act_1_sg: "~ε~- like λογῐζομαι";
    stem pass_: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ει~- like ποιεω";
    stem aorist_subj_act_1_sg: "~ει~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Σπευδω: 10 words (ᾀδω, ἀειδω, μεδω, δῐδω, σπευδω, ψευδω). Like Ζωννῡμῐ, except in 51 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σπευδω", 10, "~δω", like Ζωννῡμῐ;
    stem lemma: "~δ- like βᾰπτῐζω";
    stem imperfect: "~δ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like σβεννῡμῐ";
    stem pluperfect: "~- like ψηφῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, _, "ἐ~δᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Εὐφραινω: 10 words (σημαινω, ῥαινω, μιαινω, βλεμεαινω, κερδαινω, μελαινω). Like Σαινω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("εὐφραινω", 10, "~αινω", like Σαινω;
    stem lemma: "~αιν- like βουλευω";
    stem future_ind_act_1_sg: "~αν- like λογῐζομαι";
    stem pass_: "~ανθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾱν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ανθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱν- like ἐχω";
    stem pass: "~ανθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰ- like πορσῡνω";
    stem perfect_ind_mid_2_sg: "~ᾰν- like πορσῡνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Σειω: 10 words (ζεω, σειω, κελευω, παιω, ἀνῠω, πολεμησειω). Like Πρεσβευω, except in 35 cells: perfect_ind_act_3 du, perfect_ind_mid_1 sg, perfect_ind_mid_3 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 sg, ….
    conjugation!("σειω", 10, "~ω", like Πρεσβευω;
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~σ- like χεω";
    stem pluperfect: "~σ- like πειθω";
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "%ε~σμαι", _, _;
    perfect_ind_mid_3: "%ε~σται", derived, _;
    perfect_ind_pass_1: _, _, "%ε~σμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~σμένος ᾖς", "%ε~σμένω ἦτον", "%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "%ε~σμένος ᾖ", _, "%ε~σμένοι ὦσῐ|%ε~σμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~σμένος ὦ", _, _;
    perfect_subj_pass_3: _, _, "%ε~σμένοι ὦσῐ";
    perfect_opt_mid_1: "%ε~σμένος εἴην", _, "%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~σμένος εἴης", "%ε~σμένω εἴητον", "%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "%ε~σμένος εἴη", "%ε~σμένω εἰήτην", "%ε~σμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "%ε~σμενος";
    ),
    // Νεμω: 10 words (μενω, ἐδω, χῠνω, νεμω, δερω, δεμω). Like Βᾰδιζω, except in 73 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("νεμω", 10, "~~ω", like Βᾰδιζω;
    stem lemma: "~~- like ἐχω";
    stem imperfect: "~~- like βουλευω";
    stem future_ind_act_1_sg: "~~- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~ι~- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~- like ποιεω";
    stem pass: "~~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~η- like βουλευω";
    stem perfect_ind_mid_2_sg: "~~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Στραγγᾰλοομαι: 9 words (στραγγᾰλοομαι, χειροομαι, ἀπῐχθῠοομαι, κᾰτοικειοομαι, ἐνᾰντῐοομαι, δεξῐοομαι). Like Ἀξῐοω, except in 89 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("στραγγᾰλοομαι", 9, "~οομαι", like Ἀξῐοω;
    stem future_ind_act_1_sg: "~ωσ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ωσ- like ἑπομαι";
    ind_act_1: "~οομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~οι", _, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~οι", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_3: "~ουσθω", _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_2: _, "ἐ~ουσθον", _;
    imperfect_pass_2: _, derived, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Ζωγρᾰφεω: 9 words (κᾰταφρονεω, κᾰταργεω, κᾰτηγορεω, λοιπογρᾰφεω, τερᾰτολογεω, τερᾰτουργεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζωγρᾰφεω", 9, "~ᾰ~εω", like Πεμπω;
    stem lemma: "~α~- like ποιεω";
    stem imperfect: "~α~- like ποιεω";
    stem future_ind_act_1_sg: "~α~ησ- like ποιεω";
    stem pass_: "~α~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~α~ησ- like ποιεω";
    stem pass: "~α~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~α~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α~η- like βουλευω";
    stem perfect_ind_mid_2_sg: "~α~η- like ποιεω";
    stem pluperfect_act: "~α~ηκειν- like ποιεω";
    stem pluperfect: "~α~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἐξερχομαι: 9 words (ἐξερχομαι, εἰσερχομαι, ἀπερχομαι, προσερχομαι, δῐερχομαι, πᾰρερχομαι). Like Θωᾰω, except in 65 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_3 du, ….
    conjugation!("ἐξερχομαι", 9, "~ερχομαι", like Θωᾰω;
    stem lemma: "~ερχ- like εἰσερχομαι";
    stem imperfect: "~ηρχ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ελευσ- like εἰσερχομαι";
    stem aorist_ind_act_1_sg: "~ηλθ- like εἰσερχομαι";
    stem aorist_subj_act_1_sg: "~ελθ- like εἰσερχομαι";
    stem perfect_ind_act_1_sg: "~εληλ- like εἰσερχομαι";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    pluperfect_act_1: "~εληλῠθειν", _, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Δαινῡμῐ: 9 words (δεικνῡμῐ, ὀρνῡμῐ, ὀμνῡμῐ, δαινῡμῐ, στορνῡμῐ, ἐπορνῡμῐ). Like Ζωννῡμῐ, except in 74 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δαινῡμῐ", 9, "~νῡμῐ", like Ζωννῡμῐ;
    stem lemma: "~ν- like σβεννῡμῐ";
    stem imperfect: "~ν- like σβεννῡμῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Σῑνομαι: 9 words (ἑζομαι, ἐρομαι, ἁλῐσκομαι, ἁλλομαι, κᾰθεζομαι, σῑνομαι). Like Πῠρσαινω, except in 60 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_pass_1 sg, ….
    conjugation!("σῑνομαι", 9, "~ομαι", like Πῠρσαινω;
    stem lemma: "~- like σῑνομαι";
    stem imperfect: "~- like σῑνομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~- like ἐχω";
    stem aorist_subj_act_1_sg: "~- like ἐχω";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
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
    // Λῡω: 9 words (λῡω, δῡω, βλῡω, καμμῡω, καταμῡω, κᾰσσῡω). Like Ἀλῠω, except in 87 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, subj_mid_2 sg, ….
    conjugation!("λῡω", 9, "~ῡω", like Ἀλῠω;
    stem lemma: "~ῡ- like βουλευω";
    stem imperfect: "~ῡ- like βουλευω";
    stem future_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem pass_: "~ῠθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῠθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡσ- like ποιεω";
    stem pass: "~ῠθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠκ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ῠ- like ποιεω";
    stem pluperfect_act: "~ῠκειν- like ποιεω";
    stem pluperfect: "~ῠ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_3: derived, _, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "%ε~ῠμαι", _, _;
    perfect_ind_mid_3: "%ε~ῠται", derived, _;
    perfect_ind_pass_1: _, _, "%ε~ῠμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "%ε~ῠμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~ῠμένος ᾖς", "%ε~ῠμένω ἦτον", "%ε~ῠμένοι ἦτε";
    perfect_subj_mid_3: "%ε~ῠμένος ᾖ", _, "%ε~ῠμένοι ὦσῐ|%ε~ῠμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~ῠμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~ῠμένος εἴην", _, "%ε~ῠμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~ῠμένος εἴης", "%ε~ῠμένω εἴητον", "%ε~ῠμένοι εἴητε";
    perfect_opt_mid_3: "%ε~ῠμένος εἴη", "%ε~ῠμένω εἰήτην", "%ε~ῠμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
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
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "%ε~ῡσεσθαι";
    participle_perf: _, _, "%ε~ῠμενος";
    participle_futp: _, _, "%ε~ῡσομενος";
    ),
    // Τελεω: 9 words (ἐμεω, ἀρκεω, τελεω, καταπαιδεραστεω, βδεω, ἀμνηστεω). Like Ἐξηγεομαι, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τελεω", 9, "~εω", like Ἐξηγεομαι;
    stem lemma: "~- like τελεω";
    stem future_ind_act_1_sg: "~- like λογῐζομαι";
    stem pass_: "~εσθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~εσθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~εσ- like ἐχω";
    stem pass: "~εσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~εσ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~εσ- like χεω";
    stem pluperfect_act: "~εκειν- like ποιεω";
    stem pluperfect: "~εσ- like πειθω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Βουλομαι: 9 words (πετομαι, βουλομαι, οἰομαι, οἰχομαι, κελομαι, ἀχθομαι). Like Μηκᾰομαι, except in 39 cells: ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_3 du, subj_pass_1 sg, subj_pass_1 pl, ….
    conjugation!("βουλομαι", 9, "~ομαι", like Μηκᾰομαι;
    stem lemma: "~- like οἰομαι";
    stem imperfect: "~- like σῑνομαι";
    stem aorist_ind_pass_1_sg: "~ηθην- like ποιεω";
    stem pass: "~ηθ- like ἐχω";
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: derived, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    participle_aor: _, derived, _;
    ),
    // Κᾰθιδρῡω: 8 words (ἰᾱτρευω, ἰσχῡω, ἑλκω, κᾰθιδρῡω, εἰκω, ἐρῡκω). Like Ποικιλλω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κᾰθιδρῡω", 8, "~ω", like Ποικιλλω;
    stem lemma: "~- like βουλευω";
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem aorist_ind_act_1_sg: "~σ- like εὐλογεω";
    stem aorist_subj_act_1_sg: "~σ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Πλᾰσσω: 8 words (πλᾰσσω, πᾰσσω, βρᾰσσω, ἱμᾰσσω, ἐρεσσω, βλῐσσω). Like Λεγομαι, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πλᾰσσω", 8, "~σω", like Λεγομαι;
    stem lemma: "~σ- like βουλευω";
    stem imperfect: "~σ- like ἐχω";
    stem future_ind_act_1_sg: "~- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like ἐχω";
    stem aorist_subj_act_1_sg: "~- like ποιεω";
    stem perfect_ind_mid_2_sg: "~- like χεω";
    stem pluperfect: "~- like πειθω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~ομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~εσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ῃ", "%ε~εσθον", "%ε~εσθε";
    future_perfect_ind_pass_3: "%ε~εται", "%ε~εσθον", "%ε~ονται";
    future_perfect_opt_pass_1: "%ε~οιμην", _, "%ε~οιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~οιο", "%ε~οισθον", "%ε~οισθε";
    future_perfect_opt_pass_3: "%ε~οιτο", "%ε~οισθην", "%ε~οιντο";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "%ε~εσθαι";
    participle_futp: _, _, "%ε~ομενος";
    ),
    // Μαχομαι: 8 words (μαχομαι, πῠνθανομαι, σῠνεργαζομαι, κᾰτεργαζομαι, ἀπεχθανομαι, ἐξεργαζομαι). Like Ἐπᾰϊω, except in 137 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μαχομαι", 8, "~α~ομαι", like Ἐπᾰϊω;
    stem imperfect: "~ᾰ~- like σῑνομαι";
    stem future_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~εμᾰ~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εμᾰ~η- like εὐλογεω";
    ind_act_1: "~α~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_pass_2: "~ᾰ~ῃ", _, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ᾰ~ωμαι", _, _;
    subj_mid_2: "~ᾰ~ῃ", _, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~ᾰ~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_3: "~ᾰ~εσθω", _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    infinitive_perf: _, _, derived;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Λλῡμῐ: 8 words (εἰμῐ, δῐδωμῐ, ἀντᾰποδῐδωμῐ, πᾰρᾰδιδωμῐ, ἠμῐ, ὀλλῡμῐ). Like Πῠρσαινω, except in 73 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("λλῡμῐ", 8, "~μῐ", like Πῠρσαινω;
    ind_act_1: "~μῐ", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: "~σῐ", _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: _, _, derived;
    subj_mid_2: _, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: "~ν", _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: "~", _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Εἰρω: 8 words (εἰρω, ἐκχεω, ἀειρω, κλῠω, δῐᾰχεω, σευω). Like Κᾰθιδρῡω, except in 86 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("εἰρω", 8, "~ω", like Κᾰθιδρῡω;
    stem lemma: "~- like βᾰπτῐζω";
    stem imperfect: "~- like ἀειρω";
    stem aorist_ind_act_1_sg: "~- like ἐλπω";
    stem aorist_subj_act_1_sg: "~- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~- like ἀειρω";
    stem pluperfect: "~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Σκᾰνδᾰλῐζω: 7 words (σκᾰνδᾰλῐζω, δειγμᾰτῐζω, βλυζω, λεσβιαζω, σιφνιαζω, μῠκτηρῐζω). Like Θερᾰπευω with `ˇ` after each pattern, except in 47 cells: future_ind_pass_1 pl, future_ind_pass_2 sg, future_ind_pass_2 du, future_ind_pass_2 pl, future_ind_pass_3 sg, future_ind_pass_3 du, ….
    conjugation!("σκᾰνδᾰλῐζω", 7, "~ωˇ", like Θερᾰπευω with "ˇ";
    future_ind_pass_1: _, _, derived;
    future_ind_pass_2: derived, derived, derived;
    future_ind_pass_3: derived, "~θησεσθονˇ", derived;
    future_opt_pass_1: derived, _, derived;
    future_opt_pass_2: derived, derived, derived;
    future_opt_pass_3: derived, derived, derived;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: "%ε~κεˇ", _, "%ε~κᾱσῐˇ";
    perfect_subj_act_3: _, _, "%ε~κωσῐˇ";
    perfect_subj_mid_3: _, _, "%ε~μένοι ὦσῐˇ";
    perfect_opt_act_1: "%ε~κοιμῐˇ", _, _;
    perfect_opt_act_2: "%ε~κοιςˇ", _, _;
    perfect_opt_act_3: "%ε~κοιˇ", _, _;
    perfect_imperative_act_2: derived, _, _;
    pluperfect_act_1: "ἐ%ε~κεινˇ", _, "ἐ%ε~κεμενˇ";
    pluperfect_act_2: "ἐ%ε~κειςˇ", "ἐ%ε~κετονˇ", "ἐ%ε~κετεˇ";
    pluperfect_act_3: "ἐ%ε~κειˇ", "ἐ%ε~κετηνˇ", "ἐ%ε~κεσᾰνˇ";
    pluperfect_mid_1: "ἐ%ε~μηνˇ", _, "ἐ%ε~μεθᾰˇ";
    pluperfect_mid_2: "ἐ%ε~σοˇ", "ἐ%ε~σθονˇ", "ἐ%ε~σθεˇ";
    pluperfect_mid_3: "ἐ%ε~τοˇ", "ἐ%ε~σθηνˇ", "ἐ%ε~ντοˇ";
    infinitive_fut: _, _, derived;
    participle_fut: _, _, derived;
    ),
    // Σοφῐζω: 7 words (σοφῐζω, σῳζω, κεᾰζω, στρουθῐζω, τῠκῐζω, μερῐζω). Like Χρημᾰτῐζω, except in 14 cells: perfect_ind_mid_3 du, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, perfect_ind_pass_3 du, perfect_ind_pass_3 pl, perfect_imperative_mid_2 du, ….
    conjugation!("σοφῐζω", 7, "~ζω", like Χρημᾰτῐζω;
    stem perfect_ind_mid_2_sg: "~σ- like χεω";
    stem pluperfect: "~σ- like πειθω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀπειπον: 7 words (προσειπον, ἐξειπον, προειπον, ἀπειπον, ὑπειπον, ἐπειπον). Like Λλῡμῐ, except in 37 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_3 du, future_ind_mid_3 du, ….
    conjugation!("ἀπειπον", 7, "~ειπον", like Λλῡμῐ;
    stem future_ind_act_1_sg: "~ερ- like λογῐζομαι";
    stem pass_: "~ορρηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ειπ- like ἀνᾰγω";
    stem aorist_ind_pass_1_sg: "~ερρηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ειπ- like ἀπειπον";
    stem pass: "~ορρηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ειρηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ειρη- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ειρη- like εὐλογεω";
    ind_act_1: "~ειπον", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Λᾰγοθηρεω: 7 words (κρατεω, παιδεραστεω, φωνομᾰχεω, τερᾰτοτοκεω, λᾰγοθηρεω, λᾰβρηγορεω). Like Ζωγρᾰφεω, except in 27 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λᾰγοθηρεω", 7, "~ᾰ~εω", like Ζωγρᾰφεω;
    stem lemma: "~ᾰ~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ηθησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass: "~ᾰ~ηθ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Βαινω: 7 words (βαινω, κᾰτᾰβαινω, βᾰμβαινω, ἐπεκβαινω, εἰσᾰνᾰβαινω, ἐπαλθαινω). Like Σαινω, except in 59 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_3 du, aorist_subj_act_1 sg, aorist_subj_act_2 sg, ….
    conjugation!("βαινω", 7, "~αινω", like Σαινω;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~η- like βαινω";
    stem aorist_ind_pass_1_sg: "~ᾰθην- like ποιεω";
    stem pass: "~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εβηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εβᾰ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εβᾰ- like εὐλογεω";
    stem pluperfect: "~εβᾰ- like σκοπεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: "~ῃς", "~ητον", _;
    aorist_subj_act_3: "~ῃ", _, _;
    aorist_subj_mid_1: _, _, "~ησωμεθᾰ";
    aorist_subj_mid_2: "~ησῃ", "~ησησθον", _;
    aorist_opt_act_1: "~αιην", _, "~αιμεν";
    aorist_opt_act_2: "~αιης", _, _;
    aorist_opt_act_3: "~αιη", _, "~αιεν";
    aorist_opt_mid_1: "~ησαιμην", _, _;
    aorist_imperative_act_2: "~ηθῐ", _, "~ητε";
    aorist_imperative_act_3: _, _, "~ᾰντων";
    aorist_imperative_mid_2: "~ησαι", "~ησᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ησᾰσθων";
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἐ~εβηκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_aor: "~ᾱς", "~ησᾰμενος", _;
    ),
    // Ἡκω: 7 words (ἱληκω, ἡκω, πᾰρηκω, προσηκω, τεθνηκω, κᾰθηκω). Like Δῐωκω, except in 75 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἡκω", 7, "~κω", like Δῐωκω;
    stem lemma: "~κ- like βουλευω";
    stem imperfect: "~κ- like ἐλπω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ξ- like εὐλογεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Τελλω: 7 words (στελλω, ἀγγελλω, ὀφελλω, τῐλλω, δενδῐλλω, τελλω). Like Νεμω, except in 74 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τελλω", 7, "~~λω", like Νεμω;
    stem lemma: "~~λ- like βᾰπτῐζω";
    stem imperfect: "~~λ- like ἐχω";
    stem pass_: "~~θησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ι~- like ἐχω";
    stem aorist_subj_act_1_sg: "~ι~- like ἐχω";
    stem perfect_ind_act_1_sg: "~τα~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~τα~- like ἐλπω";
    stem pluperfect: "~τα~- like σφᾰλλω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "~τα~σαι", "~τα~θον", _;
    perfect_ind_mid_3: _, _, "~τα~ᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "~τα~θε";
    perfect_ind_pass_3: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "~τᾱ~θαι", _;
    ),
    // Φειδομαι: 7 words (εἰδομαι, ἐλδομαι, μελδομαι, ἡδομαι, μηδομαι, λῐνδομαι). Like Λλῡμῐ, except in 71 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ….
    conjugation!("φειδομαι", 7, "~δομαι", like Λλῡμῐ;
    stem imperfect: "~δ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~σ- like εἰσερχομαι";
    stem pass_: "~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~σ- like ἑπομαι";
    ind_act_1: "~δομαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "~δομαι", _, "~δομεθᾰ";
    ind_mid_2: "~δῃ|~δει", _, _;
    ind_mid_3: _, "~δεσθον", _;
    ind_pass_2: "~δῃ", "~δεσθον", "~δεσθε";
    ind_pass_3: "~δεται", "~δεσθον", "~δονται";
    subj_mid_1: "~δωμαι", _, "~δωμεθᾰ";
    subj_mid_2: "~δῃ", "~δησθον", _;
    subj_mid_3: "~δηται", _, "~δωνται";
    subj_pass_2: "~δῃ", _, "~δησθε";
    opt_mid_1: "~δοιμην", _, "~δοιμεθᾰ";
    opt_mid_2: "~δοιο", "~δοισθον", "~δοισθε";
    opt_mid_3: "~δοιτο", "~δοισθην", "~δοιντο";
    present_imperative_mid_2: "~δου", "~δεσθον", "~δεσθε";
    present_imperative_mid_3: "~δεσθω", _, "~δεσθων";
    present_imperative_pass_2: _, "~δεσθον", "~δεσθε";
    present_imperative_pass_3: _, "~δεσθων", "~δεσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~σμαι", _, _;
    perfect_ind_mid_2: "%ε~σαι", "%ε~σθον", _;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~δᾰται";
    perfect_subj_mid_1: _, _, "%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~σμένος ᾖς", "%ε~σμένω ἦτον", "%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "%ε~σμένος ᾖ", _, "%ε~σμένοι ὦσῐ";
    perfect_opt_mid_1: "%ε~σμένος εἴην", _, "%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~σμένος εἴης", "%ε~σμένω εἴητον", "%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "%ε~σμένος εἴη", "%ε~σμένω εἰήτην", "%ε~σμένοι εἴησᾰν";
    perfect_imperative_mid_2: "%ε~σο", _, "%ε~σθε";
    perfect_imperative_mid_3: _, _, "%ε~σθων";
    infinitive_pres: _, _, "~δεσθαι";
    participle_pres: _, _, "~δομενος";
    ),
    // Ποιμαινω: 7 words (ἐπῐφαινω, ποιμαινω, σκῠδμαινω, χλῑαινω, λῑμαινω, ἀλινω). Like Μαχομαι, except in 84 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, subj_mid_2 sg, ….
    conjugation!("ποιμαινω", 7, "~~ινω", like Μαχομαι;
    stem lemma: "~~ιν- like βᾰπτῐζω";
    stem imperfect: "~~ιν- like ποιμαινω";
    stem future_ind_act_1_sg: "~~ν- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~~ν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~~νθην- like ποιεω";
    stem pass: "~~νθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~- like πορσῡνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_3: derived, _, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~~νω", _, _;
    aorist_subj_act_2: "~~νῃς", "~~νητον", _;
    aorist_subj_act_3: "~~νῃ", _, _;
    aorist_subj_mid_1: _, _, "~~νωμεθᾰ";
    aorist_subj_mid_2: derived, "~~νησθον", _;
    aorist_opt_act_1: "~~ναιμῐ", _, "~~ναιμεν";
    aorist_opt_act_2: "~~νειᾰς", _, _;
    aorist_opt_act_3: "~~νειε", _, "~~νειᾰν";
    aorist_opt_mid_1: "~~ναιμην", _, _;
    aorist_imperative_act_2: "~~νον", _, "~~νᾰτε";
    aorist_imperative_act_3: _, _, "~~νᾰντων";
    aorist_imperative_mid_2: "~~ναι", "~~νᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~~νᾰσθων";
    perfect_ind_mid_2: "%ε~~νσαι", "%ε~~νθον", _;
    perfect_ind_mid_3: _, _, "%ε~~νᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~~νθε";
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~~νσο", _, "%ε~~νθε";
    perfect_imperative_mid_3: _, _, "%ε~~νθων";
    perfect_imperative_pass_2: _, _, "%ε~~νθε";
    perfect_imperative_pass_3: "%ε~~νθω", "%ε~~νθων", "%ε~~νθων";
    infinitive_aor: "~ᾱν~ι", _, _;
    infinitive_perf: _, "%ε~ᾱνθ~ι", _;
    participle_aor: "~~νᾱς", "~~νᾰμενος", _;
    ),
    // Ἐπεξειμι: 6 words (ἐξειμι, ἀπειμι, κᾰτειμῐ, προσειμι, προειμι, ἐπεξειμι). Like Λλῡμῐ, except in 32 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐπεξειμι", 6, "~ειμι", like Λλῡμῐ;
    ind_act_1: "~ειμι", _, "~ῐμεν";
    ind_act_2: "~ει", "~ῐτον", _;
    ind_act_3: "~εισῐ|~εισῐν", _, "~ῐᾱσῐ|~ῐᾱσῐν";
    subj_act_1: "~ῐω", _, "~ῐωμεν";
    subj_act_2: "~ῐῃς", "~ῐητον", _;
    subj_act_3: "~ῐῃ", _, "~ῐωσῐ|~ῐωσῐν";
    opt_act_1: "~ῐοιμῐ", _, "~ῐοιμεν";
    opt_act_2: "~ῐοις", "~ῐοιτον", "~ῐοιτε";
    opt_act_3: "~ῐοι", "~ῐοιτην", "~ῐοιεν";
    present_imperative_act_2: "~ῐθῐ", _, "~ῐτε";
    present_imperative_act_3: _, _, "~ῐοντων";
    imperfect_act_1: "~ῃᾰ|~ῃειν", _, "~ῃμεν";
    imperfect_act_2: "~ῃεισθᾰ|~ῃεις", "~ῃτον", "~ῃτε";
    imperfect_act_3: "~ῃειν|~ῃει", _, "~ῃσᾰν|~ῃεσᾰν";
    infinitive_pres: "~ῐεναι", _, _;
    participle_pres: "~ῐων", _, _;
    ),
    // Πᾰρεχω: 6 words (ἐπεχω, προσεχω, πᾰρεχω, ἀπεχω, περιεχω, ἀνεχω). Like Πῠρσαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πᾰρεχω", 6, "~εχω", like Πῠρσαινω;
    stem lemma: "~εχ- like βᾰπτῐζω";
    stem imperfect: "~ειχ- like ἀειρω";
    stem future_ind_act_1_sg: "~εξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εσχ- like ἀνᾰγω";
    stem aorist_subj_act_1_sg: "~ᾰσχ- like πᾰρεχω";
    stem perfect_ind_act_1_sg: "~εσχηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εσχη- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εσχη- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Θηραω: 6 words (ἐαω, θηραω, ἀπερᾱω, ἐξερᾱω, θῡμῐαω, φωραω). Like Νῑκαω, except in 33 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, perfect_ind_act_3 du, ….
    conjugation!("θηραω", 6, "~αω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ᾱσ- like γῡροω";
    stem pass_: "~ᾱθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾱθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ποιεω";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾱκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ᾰ- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ρρῑπτω: 6 words (σκηπτω, ῥᾰπτω, ῥῑπτω, σκᾰπτω, ρρῑπτω, ρρᾰπτω). Like Χᾰλεπτω, except in 83 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ρρῑπτω", 6, "~πτω", like Χᾰλεπτω;
    stem lemma: "~πτ- like βουλευω";
    stem imperfect: "~πτ- like σκηπτω";
    stem future_ind_act_1_sg: "~ψ- like ποιεω";
    stem pass_: "~φησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φην- like ποιεω";
    stem pass: "~φ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~- like σκηπτω";
    stem perfect_ind_mid_2_sg: "~- like σκηπτω";
    stem pluperfect: "~- like σκηπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἐ~φειν", _, _;
    pluperfect_pass_1: derived, _, _;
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
    // Ξῠλλᾰμβᾰνω: 6 words (ἐπῐλᾰμβᾰνω, προλᾰμβᾰνω, ὑπολᾰμβᾰνω, ἀπολᾰμβᾰνω, ξῠλλᾰμβᾰνω, προσλαμβᾰνω). Like Μαχομαι, except in 62 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, subj_mid_2 sg, ….
    conjugation!("ξῠλλᾰμβᾰνω", 6, "~~λᾰμβᾰνω", like Μαχομαι;
    stem lemma: "~~λᾰμβᾰν- like βᾰπτῐζω";
    stem imperfect: "~νε~ᾰμβᾰν- like ἀειρω";
    stem future_ind_act_1_sg: "~~ληψ- like ἑπομαι";
    stem pass_: "~~ληφθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~νε~ᾰβ- like ἀνᾰγω";
    stem aorist_ind_pass_1_sg: "~νε~ηφθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~λᾰβ- like ἀπειπον";
    stem pass: "~~ληφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~νει~ηφ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~νει~η- like ἐπῐλᾰμβᾰνω";
    stem perfect_ind_mid_2_sg: "~νει~η- like ἐπῐλᾰμβᾰνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_3: derived, _, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Περιειμι: 6 words (πᾰρειμι, ἐπειμι, μετειμι, περιειμι, ἐνειμι, σῠνειμῐ). Like Ἐπεξειμι, except in 36 cells: ind_act_1 pl, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, subj_act_1 sg, subj_act_1 pl, ….
    conjugation!("περιειμι", 6, "~ειμι", like Ἐπεξειμι;
    ind_act_1: _, _, "~εσμεν";
    ind_act_2: _, "~εστον", _;
    ind_act_3: "~εστι", _, "~εισι";
    subj_act_1: "~ω", _, "~ωμεν";
    subj_act_2: "~ῃς", "~ητον", _;
    subj_act_3: "~ῃ", _, "~ωσι";
    opt_act_1: "~ειην", _, "~ειημεν";
    opt_act_2: "~ειης", "~ειητον", "~ειητε";
    opt_act_3: "~ειη", "~ειητην", "~ειησαν";
    present_imperative_act_2: "~ισθι", _, "~εστε";
    present_imperative_act_3: _, _, "~εστων";
    imperfect_act_1: "~η", _, "~ημεν";
    imperfect_act_2: "~ησθα", "~ηστον", "~ητε";
    imperfect_act_3: "~ην", _, "~ησαν";
    future_ind_mid_1: "~εσομαι", _, _;
    future_ind_mid_2: "~εσῃ", "~εσεσθον", _;
    future_ind_mid_3: "~εσται", _, _;
    future_opt_mid_1: "~εσοιμην", _, _;
    future_opt_mid_3: "~εσοιτο", _, _;
    infinitive_pres: "~ειναι", _, _;
    participle_pres: "~ων", _, _;
    ),
    // Ἀποκωλῡω: 6 words (ἀπολεγω, ἀποδῠω, ἐπαπολῡω, ἀποκωλῡω, ὑποφερω, ἀποθραυω). Like Ποιμαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀποκωλῡω", 6, "~ο~ω", like Ποιμαινω;
    stem lemma: "~ο~- like βᾰπτῐζω";
    stem imperfect: "~ε~- like ἀειρω";
    stem future_ind_act_1_sg: "~ο~σ- like ἐχω";
    stem pass_: "~ο~θησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~σ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ε~θην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ο~σ- like ἐχω";
    stem pass: "~ο~θ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ο%ε~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ο%ε~- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ο%ε~- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ἐνᾰττῐκῐζω: 6 words (ἐξᾰφᾰνῐζω, σῠνᾰρπᾰζω, δῐᾰρπᾰζω, ὑπερᾰττῐκῐζω, ἐνᾰττῐκῐζω, ἐξᾰττῐκῐζω). Like Ἐπᾰϊω, except in 62 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐνᾰττῐκῐζω", 6, "~ᾰ~ζω", like Ἐπᾰϊω;
    stem lemma: "~ᾰ~ζ- like βουλευω";
    stem imperfect: "~η~ζ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~- like λογῐζομαι";
    stem pass_: "~ᾰ~σθησ- like ποιεω";
    stem pass: "~ᾰ~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~η~κ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~η~σ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η~- like σῠνᾰρπᾰζω";
    stem pluperfect: "~η~- like σῠνᾰρπᾰζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Βῐᾰζομαι: 6 words (στοχᾰζομαι, ἐργᾰζομαι, λᾰζομαι, ἀσπᾰζομαι, βῐᾰζομαι, ἰχθῠᾰζομαι). Like Φειδομαι, except in 56 cells: ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_3 du, subj_pass_1 sg, subj_pass_1 pl, ….
    conjugation!("βῐᾰζομαι", 6, "~ζομαι", like Φειδομαι;
    stem lemma: "~ζ- like οἰομαι";
    stem imperfect: "~ζ- like σῑνομαι";
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_ind_pass_1_sg: "~σθην- like ποιεω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σ- like βουλευω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~σθε";
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_pass_2: _, _, "%ε~σθε";
    perfect_imperative_pass_3: "%ε~σθω", "%ε~σθων", "%ε~σθων";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~σθαι", _;
    ),
    // Πληττω: 6 words (φῠλᾰττω, κηρῡττω, πληττω, σᾰττω, ἀλλᾰττω, ριττω). Like Ληγω, except in 34 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πληττω", 6, "~ττω", like Ληγω;
    stem lemma: "~ττ- like βουλευω";
    stem imperfect: "~ττ- like βουλευω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem pass_: "~γησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~γην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~γ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~γ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_mid_3: _, _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    ),
    // Χραω: 5 words (χραω, σκῐαω, ἀπαγχοναω, πασχητῐαω, λουτῐαω). Like Νῑκαω, except in 5 cells: pluperfect_pass_1 sg, pluperfect_pass_2 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("χραω", 5, "~αω", like Νῑκαω;
    stem pass_: "~ησθησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ησθην- like ποιεω";
    stem pass: "~ησθ- like ἐχω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Πρεπω: 5 words (τρεπω, πρεπω, πᾰρεκτρεπω, σκεπω, ρρεπω). Like Ληγω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πρεπω", 5, "~επω", like Ληγω;
    stem lemma: "~επ- like βᾰπτῐζω";
    stem imperfect: "~επ- like ἐχω";
    stem future_ind_act_1_sg: "~εψ- like ἐχω";
    stem pass_: "~απησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~εφθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~εψ- like ἐχω";
    stem pass: "~εφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~οφ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α- like πρεπω";
    stem pluperfect_act: "~οφειν- like ποιεω";
    stem pluperfect: "~α- like πρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "%ε~αψαι", "%ε~αφθον", _;
    perfect_ind_mid_3: _, _, "%ε~αφᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~αφθε";
    perfect_ind_pass_3: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~ᾱφθαι", _;
    ),
    // Μᾰρτῠρεω: 5 words (μᾰρτῠρεω, λοιδορεω, μᾰραυγεω, δονεω, κερτομεω). Like Ποιεω, except in 19 cells: future_perfect_ind_mid_1 sg, future_perfect_ind_mid_3 du, future_perfect_ind_pass_1 pl, future_perfect_ind_pass_2 sg, future_perfect_ind_pass_2 du, future_perfect_ind_pass_2 pl, ….
    conjugation!("μᾰρτῠρεω", 5, "~εω", like Ποιεω;
    stem aorist_ind_pass_1_sg: "~ηθην- like ἐλπω";
    stem pass: "~ηθ- like ἐλπῐζω";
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
    // Ἐγγῐζω: 5 words (ἐγγῐζω, ἐλπῐζω, ἐρεθῐζω, ἐνᾰρῐζω, ἐρῐζω). Like Βουλευω, except in 111 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐγγῐζω", 5, "ἐ~ζω", like Βουλευω;
    stem imperfect: "~ζ- like ἐλπῐζω";
    stem future_ind_act_1_sg: "~- like ἐλπῐζω";
    stem pass_: "~σθησ- like ἐλπῐζω";
    stem aorist_ind_act_1_sg: "~σ- like ἐλπῐζω";
    stem aorist_ind_pass_1_sg: "~σθην- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~σ- like ἐλπῐζω";
    stem pass: "~σθ- like ἐλπῐζω";
    stem perfect_ind_act_1_sg: "~κ- like ἐλπῐζω";
    stem perfect_ind_mid_1_sg: "~σ- like ἐλπῐζω";
    ind_act_1: "ἐ~ζω", _, "ἐ~ζομεν";
    ind_act_2: "ἐ~ζεις", "ἐ~ζετον", _;
    ind_act_3: "ἐ~ζει", _, "ἐ~ζουσῐ|ἐ~ζουσῐν";
    ind_mid_1: "ἐ~ζομαι", _, "ἐ~ζομεθᾰ";
    ind_mid_2: "ἐ~ζῃ|ἐ~ζει", _, _;
    ind_mid_3: _, "ἐ~ζεσθον", _;
    ind_pass_2: _, "ἐ~ζεσθον", "ἐ~ζεσθε";
    ind_pass_3: "ἐ~ζεται", "ἐ~ζεσθον", "ἐ~ζονται";
    subj_act_1: "ἐ~ζω", _, "ἐ~ζωμεν";
    subj_act_2: "ἐ~ζῃς", _, _;
    subj_act_3: "ἐ~ζῃ", "ἐ~ζητον", "ἐ~ζωσῐ|ἐ~ζωσῐν";
    subj_mid_1: _, _, "ἐ~ζωμεθᾰ";
    subj_mid_2: _, "ἐ~ζησθον", _;
    subj_mid_3: "ἐ~ζηται", _, "ἐ~ζωνται";
    subj_pass_1: "ἐ~ζωμαι", _, _;
    subj_pass_2: _, _, "ἐ~ζησθε";
    opt_act_1: "ἐ~ζοιμῐ", _, "ἐ~ζοιμεν";
    opt_act_2: "ἐ~ζοις", "ἐ~ζοιτον", "ἐ~ζοιτε";
    opt_act_3: "ἐ~ζοι", "ἐ~ζοιτην", "ἐ~ζοιεν";
    opt_mid_1: "ἐ~ζοιμην", _, "ἐ~ζοιμεθᾰ";
    opt_mid_2: "ἐ~ζοιο", "ἐ~ζοισθον", "ἐ~ζοισθε";
    opt_mid_3: "ἐ~ζοιτο", "ἐ~ζοισθην", "ἐ~ζοιντο";
    present_imperative_act_2: "ἐ~ζε", _, "ἐ~ζετε";
    present_imperative_act_3: _, _, "ἐ~ζοντων";
    present_imperative_mid_2: "ἐ~ζου", "ἐ~ζεσθον", "ἐ~ζεσθε";
    present_imperative_mid_3: _, _, "ἐ~ζεσθων";
    present_imperative_pass_2: _, "ἐ~ζεσθον", "ἐ~ζεσθε";
    present_imperative_pass_3: "ἐ~ζεσθω", "ἐ~ζεσθων", "ἐ~ζεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "ἠ~σαι", "ἠ~σθον", _;
    perfect_ind_mid_3: _, _, "ἠ~δᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "ἠ~σθε";
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἠ~σο", _, "ἠ~σθε";
    perfect_imperative_mid_3: _, _, "ἠ~σθων";
    perfect_imperative_pass_2: _, _, "ἠ~σθε";
    perfect_imperative_pass_3: "ἠ~σθω", "ἠ~σθων", "ἠ~σθων";
    pluperfect_act_1: "ἠ~κειν|ἠ~κη", _, _;
    pluperfect_act_2: "ἠ~κεις|ἠ~κης", _, _;
    pluperfect_act_3: "ἠ~κει|ἠ~κειν", _, _;
    pluperfect_mid_1: "ἠ~σμην", _, _;
    pluperfect_mid_2: "ἠ~σο", "ἠ~σθον", _;
    pluperfect_mid_3: "ἠ~στο", _, "ἠ~δᾰτο";
    pluperfect_pass_1: _, _, "ἠ~σμεθᾰ";
    pluperfect_pass_2: _, _, "ἠ~σθε";
    pluperfect_pass_3: _, "ἠ~σθην", _;
    infinitive_pres: "ἐ~ζειν", _, "ἐ~ζεσθαι";
    infinitive_perf: _, "ἠ~σθαι", _;
    participle_pres: "ἐ~ζων", _, "ἐ~ζομενος";
    ),
    // Ἀναιρεω: 5 words (ἀναιρεω, ἀφαιρεω, ἐξαιρεω, δῐαιρεω, ὑφαιρεω). Like Ληγω, except in 88 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀναιρεω", 5, "~αιρεω", like Ληγω;
    stem lemma: "~αιρ- like ποιεω";
    stem imperfect: "~ῃρ- like εὐλογεω";
    stem future_ind_act_1_sg: "~αιρησ- like ποιεω";
    stem pass_: "~αιρεθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~- like ἀναιρεω";
    stem aorist_ind_pass_1_sg: "~ῃρεθην- like ἐλπω";
    stem pass: "~αιρεθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῃρηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῃρη- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῃρη- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~ελω|~αιρησω", _, "~ελωμεν|~αιρησωμεν";
    aorist_subj_act_2: "~ελῃς|~αιρησῃς", "~ελητον|~αιρησητον", "~ελητε|~αιρησητε";
    aorist_subj_act_3: "~ελῃ|~αιρησῃ", _, "~ελωσῐ|~ελωσῐν|~αιρησωσῐ|~αιρησωσῐν";
    aorist_subj_mid_1: _, _, "~ελωμεθᾰ";
    aorist_subj_mid_2: "~ελῃ", "~ελησθον", _;
    aorist_opt_act_1: "~ελοιμῐ|~αιρησαιμῐ", _, "~ελοιμεν|~αιρησαιμεν";
    aorist_opt_act_2: "~ελοις|~αιρησειᾰς|~αιρησαις", "~ελοιτον|~αιρησαιτον", "~ελοιτε|~αιρησαιτε";
    aorist_opt_act_3: "~ελοι|~αιρησειε|~αιρησειεν|~αιρησαι", "~ελοιτην|~αιρησαιτην", "~ελοιεν|~αιρησειᾰν|~αιρησαιεν";
    aorist_opt_mid_1: "~ελοιμην", _, _;
    aorist_imperative_act_2: "~ελε|~αιρησον", "~ελετον|~αιρησᾰτον", "~ελετε|~αιρησᾰτε";
    aorist_imperative_act_3: "~ελετω|~αιρησᾰτω", "~ελετων|~αιρησᾰτων", "~ελοντων|~αιρησᾰντων";
    aorist_imperative_mid_2: "~ελου", "~ελεσθον", _;
    aorist_imperative_mid_3: _, _, "~ελεσθων";
    perfect_ind_act_3: _, derived, _;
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
    infinitive_aor: "~ελειν|~αιρησαι", _, _;
    infinitive_perf: _, _, derived;
    participle_aor: "~ελων|~αιρησᾱς", "~ελομενος", _;
    ),
    // Σῠνοικῐζω: 5 words (ἀνοικῐζω, κᾰτοικῐζω, σῠνοικῐζω, ξῠνοικῐζω, ἀποικῐζω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σῠνοικῐζω", 5, "~οι~ζω", like Πεμπω;
    stem lemma: "~οι~ζ- like βουλευω";
    stem imperfect: "~ῳ~ζ- like ἐλπω";
    stem future_ind_act_1_sg: "~οι~- like χρημᾰτῐζω";
    stem pass_: "~οι~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῳ~σ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῳ~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~οι~σ- like ποιεω";
    stem pass: "~οι~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῳ~κ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῳ~σ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῳ~- like σῠνᾰρπᾰζω";
    stem pluperfect_act: "~ῳ~κ- like εὐλογεω";
    stem pluperfect: "~ῳ~- like σῠνᾰρπᾰζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Θρῠπτω: 5 words (βᾰπτω, θρῠπτω, γνᾰμπτω, μᾰρπτω, δρῠπτω). Like Ρρῑπτω, except in 50 cells: imperfect_mid_2 du, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("θρῠπτω", 5, "~πτω", like Ρρῑπτω;
    stem imperfect: "~πτ- like βουλευω";
    stem pass_: "~φησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ψ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~φθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ποιεω";
    stem pass: "~φθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~πτ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~- like θρῠπτω";
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_1: "%ε~μμαι", _, _;
    perfect_ind_mid_3: "%ε~πται", derived, _;
    perfect_ind_pass_1: _, _, "%ε~μμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_1: _, _, "%ε~μμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~μμένος ᾖς", "%ε~μμένω ἦτον", "%ε~μμένοι ἦτε";
    perfect_subj_mid_3: "%ε~μμένος ᾖ", _, "%ε~μμένοι ὦσῐ|%ε~μμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~μμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~μμένος εἴην", _, "%ε~μμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~μμένος εἴης", "%ε~μμένω εἴητον", "%ε~μμένοι εἴητε";
    perfect_opt_mid_3: "%ε~μμένος εἴη", "%ε~μμένω εἰήτην", "%ε~μμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "%ε~μμενος";
    ),
    // Μετᾰλαμβᾰνω: 5 words (κᾰτᾰλᾰμβᾰνω, ἀνᾰλᾰμβᾰνω, προκᾰτᾰλᾰμβᾰνω, μετᾰλαμβᾰνω, ἐπᾰνᾰλᾰμβᾰνω). Like Πῠρσαινω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("μετᾰλαμβᾰνω", 5, "~ᾰλᾰμβᾰνω", like Πῠρσαινω;
    stem lemma: "~ᾰλᾰμβᾰν- like βουλευω";
    stem imperfect: "~ελᾰμβᾰν- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰληψ- like εἰσερχομαι";
    stem pass_: "~ᾰληφθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ελᾰβ- like ἀνᾰλᾰμβᾰνω";
    stem aorist_ind_pass_1_sg: "~εληφθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰλᾰβ- like ἀνᾰγω";
    stem pass: "~ᾰληφθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ειληφ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ειλη- like ἐπῐλᾰμβᾰνω";
    stem perfect_ind_mid_2_sg: "~ειλη- like ἐπῐλᾰμβᾰνω";
    stem pluperfect_act: "~ειληφ- like εὐλογεω";
    stem pluperfect: "~ειλη- like ἀνᾰλᾰμβᾰνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Μᾰρνᾰμαι: 5 words (ἐρᾰμαι, μᾰρνᾰμαι, ἀγᾰμαι, κιδνᾰμαι, λῐνᾰμαι). Like Δαμνημῐ, except in 39 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μᾰρνᾰμαι", 5, "~ᾰμαι", like Δαμνημῐ;
    ind_act_1: "~ᾰμαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~ῃ", _, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_3: "~ᾰσθω", _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_2: _, "ἐ~ᾰσθον", _;
    imperfect_pass_2: _, derived, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Μετερχομαι: 5 words (προερχομαι, σῠνερχομαι, ἐπεξερχομαι, μετερχομαι, ξῠνερχομαι). Like Ἐξερχομαι, except in 15 cells: ind_mid_2 du, ind_mid_3 du, ind_pass_2 pl, ind_pass_3 sg, ind_pass_3 pl, subj_pass_2 sg, ….
    conjugation!("μετερχομαι", 5, "~ερχομαι", like Ἐξερχομαι;
    stem perfect_ind_act_1_sg: "~εληλῠθ- like εὐλογεω";
    ind_mid_2: _, derived, _;
    ind_mid_3: _, "~ερχεσθον", _;
    ind_pass_2: _, _, derived;
    ind_pass_3: derived, _, derived;
    subj_pass_2: derived, _, derived;
    present_imperative_mid_2: _, "~ερχεσθον", _;
    present_imperative_pass_2: _, _, derived;
    present_imperative_pass_3: _, derived, derived;
    perfect_ind_act_3: _, derived, _;
    pluperfect_act_1: "~εληλυθειν", _, _;
    infinitive_pres: _, _, derived;
    participle_pres: _, _, derived;
    ),
    // Ἐξᾰκολουθεω: 5 words (πᾰρᾰμελεω, σῠνᾰδῐκεω, ξῠνᾰδῐκεω, ἀπᾰσχολεω, ἐξᾰκολουθεω). Like Λᾰγοθηρεω, except in 38 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_act_3 du, ….
    conjugation!("ἐξᾰκολουθεω", 5, "~ᾰ~εω", like Λᾰγοθηρεω;
    stem imperfect: "~η~- like εὐλογεω";
    stem aorist_ind_act_1_sg: "~η~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~η~ηθην- like ἐλπω";
    stem perfect_ind_act_1_sg: "~η~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~η~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η~η- like εὐλογεω";
    stem pluperfect_act: "~η~ηκ- like εὐλογεω";
    stem pluperfect: "~η~η- like εὐλογεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Περαινω: 5 words (κραινω, ὑγῐαινω, ὑδραινω, περαινω, τετραινω). Like Εὐφραινω, except in 25 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_act_3 du, ….
    conjugation!("περαινω", 5, "~αινω", like Εὐφραινω;
    stem imperfect: "~αιν- like βουλευω";
    stem future_ind_act_1_sg: "~ᾰν- like χρημᾰτῐζω";
    stem pass_: "~ᾰνθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱν- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰνθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱν- like ποιεω";
    stem pass: "~ᾰνθ- like ἐχω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    ),
    // Ἐκκᾰλεω: 5 words (προσκᾰλεω, σῠγκᾰλεω, προκᾰλεω, ἐγκᾰλεω, ἐκκᾰλεω).
    conjugation!("ἐκκᾰλεω", 5, "~~κᾰ~εω";
    stem lemma: "~~κᾰ~- like τελεω";
    stem imperfect: "~ξε~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~~κᾰ~εσ- like ἐχω";
    stem pass_: "~~κ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξε~ᾰ~εσ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ξε~~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~κᾰ~εσ- like ἐχω";
    stem pass: "~~κ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~κεκ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~κεκ~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~~κεκ~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Κοπτω: 5 words (κοπτω, τῠπτω, βλᾰπτω, σκωπτω, δρωπτω). Like Θρῠπτω, except in 36 cells: future_ind_pass_2 sg, aorist_subj_pass_3 pl, aorist_opt_pass_1 pl, aorist_opt_pass_2 du, aorist_opt_pass_2 pl, aorist_opt_pass_3 du, ….
    conjugation!("κοπτω", 5, "~πτω", like Θρῠπτω;
    stem pass_: "~πησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~πην- like ποιεω";
    stem pass: "~π- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like ποιεω";
    stem pluperfect_act: "~φ- like χρημᾰτῐζω";
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~πᾰται";
    pluperfect_mid_1: "ἐ%ε~μμην", _, _;
    pluperfect_mid_2: "ἐ%ε~ψο", "ἐ%ε~φθον", _;
    pluperfect_mid_3: "ἐ%ε~πτο", _, "ἐ%ε~πᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~μμεθᾰ";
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
    infinitive_futp: _, _, "%ε~ψεσθαι";
    participle_futp: _, _, "%ε~ψομενος";
    ),
    // Λειβω: 5 words (στειβω, λειβω, ἀμειβω, σεβω, στιλβω). Like Πῠρσαινω, except in 30 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λειβω", 5, "~βω", like Πῠρσαινω;
    stem lemma: "~β- like βᾰπτῐζω";
    stem imperfect: "~β- like ἐχω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Ἐρωτᾰω: 5 words (ἐρωτᾰω, ἐπερωτᾰω, ἐρᾰω, ἐρευνᾰω, ἐμπολᾰω). Like Ληγω, except in 115 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐρωτᾰω", 5, "ἐ~ᾰω", like Ληγω;
    stem future_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem aorist_ind_pass_1_sg: "~ηθην- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem pass: "~ηθ- like ἐρωτᾰω";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐρωτᾰω";
    stem perfect_ind_mid_2_sg: "~η- like ἐρωτᾰω";
    stem pluperfect: "~η- like ἐρωτᾰω";
    ind_act_1: "ἐ~ω", _, "ἐ~ωμεν";
    ind_act_2: "ἐ~ᾳς", "ἐ~ᾱτον", _;
    ind_act_3: "ἐ~ᾳ", _, "ἐ~ωσῐ|ἐ~ωσῐν";
    ind_mid_1: "ἐ~ωμαι", _, "ἐ~ωμεθᾰ";
    ind_mid_2: "ἐ~ᾳ", _, _;
    ind_mid_3: _, "ἐ~ᾱσθον", _;
    ind_pass_2: _, "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    ind_pass_3: "ἐ~ᾱται", "ἐ~ᾱσθον", "ἐ~ωνται";
    subj_act_1: "ἐ~ω", _, "ἐ~ωμεν";
    subj_act_2: "ἐ~ᾳς", _, _;
    subj_act_3: "ἐ~ᾳ", "ἐ~ᾱτον", "ἐ~ωσῐ|ἐ~ωσῐν";
    subj_mid_1: _, _, "ἐ~ωμεθᾰ";
    subj_mid_2: _, "ἐ~ᾱσθον", _;
    subj_mid_3: "ἐ~ᾱται", _, "ἐ~ωνται";
    subj_pass_1: "ἐ~ωμαι", _, _;
    subj_pass_2: _, _, "ἐ~ᾱσθε";
    opt_act_1: "ἐ~ῳην|ἐ~ῳμῐ", _, "ἐ~ῳμεν|ἐ~ῳημεν";
    opt_act_2: "ἐ~ῳης|ἐ~ῳς", "ἐ~ῳτον|ἐ~ῳητον", "ἐ~ῳτε|ἐ~ῳητε";
    opt_act_3: "ἐ~ῳη|ἐ~ῳ", "ἐ~ῳτην|ἐ~ῳητην", "ἐ~ῳεν|ἐ~ῳησᾰν";
    opt_mid_1: "ἐ~ῳμην", _, "ἐ~ῳμεθᾰ";
    opt_mid_2: "ἐ~ῳο", "ἐ~ῳσθον", "ἐ~ῳσθε";
    opt_mid_3: "ἐ~ῳτο", "ἐ~ῳσθην", "ἐ~ῳντο";
    present_imperative_act_2: "ἐ~ᾱ", _, "ἐ~ᾱτε";
    present_imperative_act_3: _, _, "ἐ~ωντων";
    present_imperative_mid_2: "ἐ~ω", "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    present_imperative_mid_3: _, _, "ἐ~ᾱσθων";
    present_imperative_pass_2: _, "ἐ~ᾱσθον", "ἐ~ᾱσθε";
    present_imperative_pass_3: "ἐ~ᾱσθω", "ἐ~ᾱσθων", "ἐ~ᾱσθων";
    imperfect_act_1: "ἠ~ων", _, _;
    imperfect_act_2: "ἠ~ᾱς", "ἠ~ᾱτον", "ἠ~ᾱτε";
    imperfect_act_3: "ἠ~ᾱ", _, "ἠ~ων";
    imperfect_mid_1: "ἠ~ωμην", _, "ἠ~ωμεθᾰ";
    imperfect_mid_2: "ἠ~ω", _, _;
    imperfect_mid_3: "ἠ~ᾱτο", _, "ἠ~ωντο";
    imperfect_pass_2: _, "ἠ~ᾱσθον", "ἠ~ᾱσθε";
    imperfect_pass_3: _, "ἠ~ᾱσθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἐ~ηθησομαι", _, _;
    future_ind_pass_3: _, "ἐ~ηθησεσθον", _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "ἠ~ημαι", _, _;
    perfect_ind_mid_3: "ἠ~ηται", derived, _;
    perfect_ind_pass_1: _, _, "ἠ~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: "ἐ~ᾱν", _, "ἐ~ᾱσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "ἐ~ων", _, "ἐ~ωμενος";
    participle_perf: _, _, "ἠ~ημενος";
    ),
    // Κρουω: 5 words (ἀκουω, κρουω, ὀρουω, κονῑω, ρουω). Like Πρεσβευω, except in 34 cells: future_ind_pass_2 sg, aorist_subj_pass_3 pl, aorist_opt_pass_1 pl, aorist_opt_pass_2 du, aorist_opt_pass_2 pl, aorist_opt_pass_3 du, ….
    conjugation!("κρουω", 5, "~ω", like Πρεσβευω;
    stem perfect_ind_mid_1_sg: "~- like χρημᾰτῐζω";
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_1: "%ε~κειν", _, _;
    pluperfect_mid_1: "%ε~σμην", _, _;
    pluperfect_mid_2: "%ε~σο", "%ε~σθον", _;
    pluperfect_mid_3: "%ε~στο", _, "%ε~σᾰτο";
    pluperfect_pass_1: _, _, "%ε~σμεθᾰ";
    pluperfect_pass_2: _, _, "%ε~σθε";
    pluperfect_pass_3: _, "%ε~σθην", _;
    ),
    // Ἀπαιτεω: 5 words (ἐπαινεω, ἀπαιτεω, ἐξαιτεω, ἐπαιτεω, πᾰραινεω). Like Πεμπω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀπαιτεω", 5, "~αι~εω", like Πεμπω;
    stem lemma: "~αι~- like ποιεω";
    stem imperfect: "~ῃ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~αι~ησ- like ἀπαιτεω";
    stem pass_: "~αι~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῃ~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῃ~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~αι~ησ- like ποιεω";
    stem pass: "~αι~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῃ~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῃ~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῃ~η- like εὐλογεω";
    stem pluperfect: "~ῃ~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "~ῃ~ηκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κηδευω: 5 words (ἀμορβευω, σκῡλευω, κῠβευω, κηδευω, τυμβευω). Like Κᾰθιδρῡω, except in 11 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, pluperfect_act_1 sg, ….
    conjugation!("κηδευω", 5, "~ω", like Κᾰθιδρῡω;
    stem imperfect: "~- like βουλευω";
    stem pass_: "~θησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~θην- like ποιεω";
    stem pass: "~θ- like ποιεω";
    stem pluperfect: "~- like σκοπεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    pluperfect_act_1: "ἐ~κειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Θλαω: 4 words (ἀγαλλιαω, θλαω, ἐλᾰω, νεᾰω). Like Θηραω, except in 57 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_1 sg, aorist_subj_act_2 sg, aorist_subj_act_2 du, aorist_subj_act_3 sg, ….
    conjugation!("θλαω", 4, "~αω", like Θηραω;
    stem future_ind_act_1_sg: "~ασ- like ἐχω";
    stem pass_: "~ασθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ασ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ασθην- like ποιεω";
    stem pass: "~ασθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ακ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α- like βουλευω";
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
    aorist_opt_act_2: "~ασειᾰς", _, _;
    aorist_opt_act_3: "~ασειε", _, "~ασειᾰν";
    aorist_opt_mid_1: "~ασαιμην", _, _;
    aorist_imperative_act_2: _, _, "~ασᾰτε";
    aorist_imperative_act_3: _, _, "~ασᾰντων";
    aorist_imperative_mid_2: _, "~ασᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ασᾰσθων";
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: "%ε~ασαι", "%ε~ασθον", _;
    perfect_ind_mid_3: _, _, "%ε~ανται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "%ε~ασθε";
    perfect_ind_pass_3: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~ᾱσθαι", _;
    participle_aor: "~ασᾱς", "~ασᾰμενος", _;
    ),
    // Μηκᾰομαι2: 4 words (ἰᾰομαι, θεᾰομαι, ἀκροᾰομαι, αἰτῐᾰομαι). Like Μηκᾰομαι, except in 38 cells: ind_act_1 sg, imperfect_mid_1 sg, imperfect_mid_1 pl, imperfect_mid_2 sg, imperfect_mid_2 du, imperfect_mid_3 sg, ….
    conjugation!("μηκᾰομαι", 4, "~ᾰομαι", like Μηκᾰομαι;
    stem future_ind_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass_: "~ᾱθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱσ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ᾱθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ᾱ- like εὐλογεω";
    ind_act_1: "~ᾰομαι", _, _;
    imperfect_mid_1: "~ωμην", _, "~ωμεθᾰ";
    imperfect_mid_2: "~ω", "~ᾱσθον", _;
    imperfect_mid_3: "~ᾱτο", _, "~ωντο";
    imperfect_pass_2: _, _, "~ᾱσθε";
    imperfect_pass_3: _, "~ᾱσθην", _;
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
    infinitive_perf: _, _, derived;
    ),
    // Ἐπᾰγγελλω: 4 words (πᾰρᾰγγελλω, ἀπᾰγγελλω, ἐπᾰγγελλω, ἀνᾰγγελλω). Like Ἐκκᾰλεω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπᾰγγελλω", 4, "~ᾰ~~λω", like Ἐκκᾰλεω;
    stem lemma: "~ᾰ~~λ- like βουλευω";
    stem imperfect: "~η~~λ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~~- like χρημᾰτῐζω";
    stem pass_: "~ᾰ~~θησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~η~ι~- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~η~~θην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ι~- like ποιεω";
    stem pass: "~ᾰ~~θ- like ποιεω";
    stem perfect_ind_act_1_sg: "~η~~κ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~η~~- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η~~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Προφερω: 4 words (προφερω, προσφερω, περῐφερω, ὑπερφερω). Like Πῠρσαινω, except in 33 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("προφερω", 4, "~φερω", like Πῠρσαινω;
    stem lemma: "~φερ- like βουλευω";
    stem imperfect: "~εφερ- like ἐλπω";
    stem future_ind_act_1_sg: "~οισ- like ποιεω";
    stem pass_: "~οισθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ηνεγκ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ηνεχθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ενεγκ- like ἐχω";
    stem pass: "~ενεχθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ενηνεχ- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    ),
    // Περῐτρεχω: 4 words (περῐτρεχω, κᾰτᾰτρεχω, ἐπιτρεχω, ἀνατρεχω). Like Μαχομαι, except in 76 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_act_3 du, ….
    conjugation!("περῐτρεχω", 4, "~τ~εχω", like Μαχομαι;
    stem lemma: "~τ~εχ- like ἐπιτρεχω";
    stem imperfect: "~ετ~εχ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~εθ~εξ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~θ~εξ- like ἐχω";
    stem perfect_ind_act_1_sg: "~δεδ~ᾰμηκ- like πεμπω";
    ind_act_3: _, derived, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    subj_act_3: _, derived, _;
    subj_mid_1: derived, _, derived;
    subj_mid_2: derived, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_2: derived, _, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: derived, _, derived;
    imperfect_mid_2: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: "~δ~ᾰμουμαι", _, _;
    future_ind_mid_2: "~δ~ᾰμει", "~δ~ᾰμεισθον", _;
    future_ind_mid_3: "~δ~ᾰμειται", _, _;
    future_opt_mid_1: "~δ~ᾰμοιμην", _, _;
    future_opt_mid_3: "~δ~ᾰμοιτο", _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    infinitive_pres: _, _, derived;
    infinitive_perf: _, derived, _;
    participle_pres: _, _, derived;
    participle_perf: _, _, derived;
    ),
    // Γελᾰω: 4 words (σπᾰω, κλᾰω, γελᾰω, ἀντῐᾰω). Like Θηραω, except in 46 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, perfect_ind_act_1 pl, ….
    conjugation!("γελᾰω", 4, "~ᾰω", like Θηραω;
    stem future_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass_: "~ᾰσθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰσθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass: "~ᾰσθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰσ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ᾰσ- like χεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Νεκραγωγεω: 4 words (κατοικεω, νεκραγωγεω, πᾰνηγῠρῐαρχεω, ἐξασθενεω). Like Λᾰγοθηρεω, except in 53 cells: ind_mid_2 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("νεκραγωγεω", 4, "~α~εω", like Λᾰγοθηρεω;
    stem imperfect: "~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ᾰ~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ᾰ~η- like εὐλογεω";
    stem pluperfect: "~ᾰ~η- like εὐλογεω";
    ind_mid_2: "~ᾰ~ει", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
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
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "~ᾰ~ηκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀνᾰπτω: 4 words (ἀνᾰπτω, ἐξᾰπτω, καθᾰπτω, ἐπῐσῠνᾰπτω). Like Ληγω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀνᾰπτω", 4, "~ᾰπτω", like Ληγω;
    stem lemma: "~ᾰπτ- like βουλευω";
    stem imperfect: "~ηπτ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰψ- like ποιεω";
    stem pass_: "~ᾰφθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ηψ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ηφθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰψ- like ποιεω";
    stem pass: "~ᾰφθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~η- like ἀνᾰπτω";
    stem perfect_ind_mid_2_sg: "~η- like ἀνᾰπτω";
    stem pluperfect: "~η- like ἀνᾰπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Πειρᾰω: 4 words (κοπῐᾰω, ἀᾰω, πειρᾰω, μειδῐᾰω). Like Θηραω, except in 36 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_3 du, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, ….
    conjugation!("πειρᾰω", 4, "~ᾰω", like Θηραω;
    stem future_ind_act_1_sg: "~ᾱσ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ᾱ- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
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
    pluperfect_mid_1: "ἐ%ε~ᾱμην", _, _;
    pluperfect_mid_2: "ἐ%ε~ᾱσο", "ἐ%ε~ᾱσθον", _;
    pluperfect_mid_3: "ἐ%ε~ᾱτο", _, "ἐ%ε~ᾱντο";
    infinitive_perf: _, _, derived;
    ),
    // Πᾰρᾰλλᾰσσω: 4 words (ἀπᾰλλᾰσσω, ὑπᾰλλᾰσσω, ἀντᾰλλᾰσσω, πᾰρᾰλλᾰσσω). Like Ποιμαινω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πᾰρᾰλλᾰσσω", 4, "~ᾰ~σσω", like Ποιμαινω;
    stem lemma: "~ᾰ~σσ- like βουλευω";
    stem imperfect: "~η~σσ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~ξ- like ποιεω";
    stem pass_: "~ᾰ~χθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~η~ξ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~η~- like πᾰρᾰλλᾰσσω";
    stem aorist_subj_act_1_sg: "~ᾰ~ξ- like ἐχω";
    stem pass: "~ᾰ~- like πᾰρᾰλλᾰσσω";
    stem perfect_ind_act_1_sg: "~η~χ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~η~- like πᾰρᾰλλᾰσσω";
    stem perfect_ind_mid_2_sg: "~η~- like πᾰρᾰλλᾰσσω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: _, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Πᾰροξῡνω: 4 words (παροτρῡνω, ἐποτρῡνω, πᾰροξῡνω, ἐξοτρῡνω). Like Ποιμαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πᾰροξῡνω", 4, "~ο~ῡνω", like Ποιμαινω;
    stem lemma: "~ο~ῡν- like βᾰπτῐζω";
    stem imperfect: "~ω~ῡν- like ἀειρω";
    stem future_ind_act_1_sg: "~ο~ῠν- like λογῐζομαι";
    stem pass_: "~ο~ῠνθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ω~ῡν- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ω~ῠνθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ο~ῡν- like ἐχω";
    stem pass: "~ο~ῠνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ω~ῠγκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ω~ῠ- like ἐπῐλᾰμβᾰνω";
    stem perfect_ind_mid_2_sg: "~ω~ῠ- like ἀνᾰπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ἐλᾰσσοω: 4 words (ἐρημοω, ἐλᾰσσοω, ἐλευθεροω, ἐπουλοω). Like Ἐρωτᾰω, except in 95 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("ἐλᾰσσοω", 4, "ἐ~οω", like Ἐρωτᾰω;
    stem imperfect: "~ου- like ἐλᾰσσοω";
    stem future_ind_act_1_sg: "~ωσ- like ἐλᾰσσοω";
    stem pass_: "~ωθησ- like ἐλπῐζω";
    stem aorist_ind_act_1_sg: "~ωσ- like ἐλπῐζω";
    stem aorist_ind_pass_1_sg: "~ωθην- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~ωσ- like ἐλπῐζω";
    stem pass: "~ωθ- like ἐλπῐζω";
    stem perfect_ind_act_1_sg: "~ωκ- like ἐρωτᾰω";
    stem perfect_ind_mid_1_sg: "~ω- like ἐλπῐζω";
    stem perfect_ind_mid_2_sg: "~ω- like ἐρωτᾰω";
    stem pluperfect: "~ω- like ἐρωτᾰω";
    ind_act_1: _, _, "ἐ~ουμεν";
    ind_act_2: "ἐ~οις", "ἐ~ουτον", _;
    ind_act_3: "ἐ~οι", _, "ἐ~ουσῐ|ἐ~ουσῐν";
    ind_mid_1: "ἐ~ουμαι", _, "ἐ~ουμεθᾰ";
    ind_mid_2: "ἐ~οι", _, _;
    ind_mid_3: _, "ἐ~ουσθον", _;
    ind_pass_2: _, "ἐ~ουσθον", "ἐ~ουσθε";
    ind_pass_3: "ἐ~ουται", "ἐ~ουσθον", "ἐ~ουνται";
    subj_act_2: "ἐ~οις", _, _;
    subj_act_3: "ἐ~οι", "ἐ~ωτον", _;
    subj_mid_2: _, "ἐ~ωσθον", _;
    subj_mid_3: "ἐ~ωται", _, _;
    subj_pass_2: _, _, "ἐ~ωσθε";
    opt_act_1: "ἐ~οιην|ἐ~οιμῐ", _, "ἐ~οιμεν|ἐ~οιημεν";
    opt_act_2: "ἐ~οιης|ἐ~οις", "ἐ~οιτον|ἐ~οιητον", "ἐ~οιτε|ἐ~οιητε";
    opt_act_3: "ἐ~οιη|ἐ~οι", "ἐ~οιτην|ἐ~οιητην", "ἐ~οιεν|ἐ~οιησᾰν";
    opt_mid_1: "ἐ~οιμην", _, "ἐ~οιμεθᾰ";
    opt_mid_2: "ἐ~οιο", "ἐ~οισθον", "ἐ~οισθε";
    opt_mid_3: "ἐ~οιτο", "ἐ~οισθην", "ἐ~οιντο";
    present_imperative_act_2: "ἐ~ου", _, "ἐ~ουτε";
    present_imperative_act_3: _, _, "ἐ~ουντων";
    present_imperative_mid_2: "ἐ~ου", "ἐ~ουσθον", "ἐ~ουσθε";
    present_imperative_mid_3: _, _, "ἐ~ουσθων";
    present_imperative_pass_2: _, "ἐ~ουσθον", "ἐ~ουσθε";
    present_imperative_pass_3: "ἐ~ουσθω", "ἐ~ουσθων", "ἐ~ουσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἠ~ωκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: "ἐ~ουν", _, "ἐ~ουσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "ἐ~ουμενος";
    ),
    // Πᾰρᾰγῐγνομαι: 4 words (ὑπογῐγνομαι, πᾰρᾰγῐγνομαι, περῐγῐγνομαι, ῠγγῐγνομαι). Like Ἐκκᾰλεω, except in 124 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_pass_1 sg, ….
    conjugation!("πᾰρᾰγῐγνομαι", 4, "~~γῐγ~ομαι", like Ἐκκᾰλεω;
    stem lemma: "~~γῐγ~- like οἰομαι";
    stem imperfect: "~νε%ῐ~~- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~~γε~ησ- like ἑπομαι";
    stem pass_: "~~γε~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~νε~ε~- like ὑπογῐγνομαι";
    stem aorist_ind_pass_1_sg: "~νε~ε~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~γε~- like ὑπογῐγνομαι";
    stem pass: "~~γε~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~γεγο~- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~γεγε~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~~γεγε~η- like εὐλογεω";
    stem pluperfect: "~νε~εγε~η- like εὐλογεω";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "~νε~εγο~ειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    infinitive_perf: _, _, derived;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Κυκλοω: 4 words (κυκλοω, γυμνοω, ἀπολυτροω, ἐκλυτροω). Like Ποιμαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κυκλοω", 4, "~υ~οω", like Ποιμαινω;
    stem lemma: "~ῠ~- like γῡροω";
    stem imperfect: "~ῠ~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass_: "~ῠ~ωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~ωθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass: "~ῠ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκῠ~ωκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εκῠ~ω- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εκῠ~ω- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ψᾱω: 4 words (δῐψᾱω, νᾱω, ψᾱω, σμᾰω). Like Νῑκαω, except in 78 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ψᾱω", 4, "~ᾱω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ησ- like ἀπαιτεω";
    stem perfect_ind_mid_1_sg: "~η- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~η- like σκοπεω";
    ind_act_2: "~ῃς", "~ητον", _;
    ind_act_3: "~ῃ", _, _;
    ind_mid_2: "~ῃ", _, _;
    ind_mid_3: _, "~ησθον", _;
    ind_pass_2: _, "~ησθον", "~ησθε";
    ind_pass_3: "~ηται", "~ησθον", _;
    subj_act_2: "~ῃς", _, _;
    subj_act_3: "~ῃ", "~ητον", _;
    subj_mid_2: _, "~ησθον", _;
    subj_mid_3: "~ηται", _, _;
    subj_pass_2: _, _, "~ησθε";
    present_imperative_act_2: "~η", _, "~ητε";
    present_imperative_mid_2: _, "~ησθον", "~ησθε";
    present_imperative_mid_3: _, _, "~ησθων";
    present_imperative_pass_2: _, "~ησθον", "~ησθε";
    present_imperative_pass_3: "~ησθω", "~ησθων", "~ησθων";
    imperfect_act_2: "ἐ~ης", "ἐ~ητον", "ἐ~ητε";
    imperfect_act_3: "ἐ~η", _, _;
    imperfect_mid_3: "ἐ~ητο", _, _;
    imperfect_pass_2: _, "ἐ~ησθον", "ἐ~ησθε";
    imperfect_pass_3: _, "ἐ~ησθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: "~ην", _, "~ησθαι";
    infinitive_perf: _, _, derived;
    ),
    // Ἐπαιρω: 4 words (κᾰθαιρω, ἐπαιρω, δῐαιρω, ῥῠπαινω). Like Ἐνᾰττῐκῐζω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπαιρω", 4, "~αι~ω", like Ἐνᾰττῐκῐζω;
    stem lemma: "~αι~- like βουλευω";
    stem imperfect: "~ῃ~- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~- like χρημᾰτῐζω";
    stem pass_: "~ᾰ~θησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~η~- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~η~θην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~- like ποιεω";
    stem pass: "~ᾰ~θ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~η~- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Βᾰθῠνω: 4 words (βᾰρῠνω, βᾰθῠνω, πλᾰτῠνω, βρᾰδῠνω). Like Ποιμαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βᾰθῠνω", 4, "~ᾰ~ῠνω", like Ποιμαινω;
    stem lemma: "~ᾰ~ῠν- like βᾰπτῐζω";
    stem imperfect: "~ᾰ~ῠν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰ~ῠν- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ῡνθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem pass: "~ᾰ~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εβᾱ~ῠγκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εβᾰ~ῡσ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εβᾰ~ῡσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ἐξορκῐζω: 4 words (ἀφορῐζω, προορῐζω, ἐξορκῐζω, ἑορτᾰζω). Like Ἀποκωλῡω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐξορκῐζω", 4, "~ο~ζω", like Ἀποκωλῡω;
    stem lemma: "~ο~ζ- like βουλευω";
    stem imperfect: "~ω~ζ- like ἐλπω";
    stem future_ind_act_1_sg: "~ο~- like χρημᾰτῐζω";
    stem pass_: "~ο~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ω~σ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ω~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ο~σ- like ποιεω";
    stem pass: "~ο~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ω~κ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ω~σ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ω~- like σῠνᾰρπᾰζω";
    stem pluperfect_act: "~ω~κ- like εὐλογεω";
    stem pluperfect: "~ω~- like σῠνᾰρπᾰζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ὑπᾰνᾰχωρεω: 4 words (ὑπᾰνᾰχωρεω, δῐασκοπεω, ἐπᾰνᾰχωρεω, κᾰτᾰπονεω). Like Νεκραγωγεω, except in 47 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_act_3 du, ….
    conjugation!("ὑπᾰνᾰχωρεω", 4, "~ᾰ~εω", like Νεκραγωγεω;
    stem imperfect: "~ε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἀπαιτεω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ε~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ%ε~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ᾰ%ε~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ᾰ%ε~η- like εὐλογεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Στεινω: 4 words (ἐκτεινω, τεινω, θεινω, στεινω). Like Βαινω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("στεινω", 4, "~εινω", like Βαινω;
    stem lemma: "~ειν- like βᾰπτῐζω";
    stem imperfect: "~ειν- like ἐχω";
    stem future_ind_act_1_sg: "~εν- like λογῐζομαι";
    stem pass_: "~ᾰθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ειν- like ἐχω";
    stem aorist_subj_act_1_sg: "~ειν- like ἐχω";
    stem perfect_ind_act_1_sg: "~ετᾰκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ετᾰ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ετᾰ- like εὐλογεω";
    stem pluperfect: "~ετᾰ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "~ετᾰκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Προβαλλω: 4 words (προβαλλω, διαβαλλω, ἀτασθαλλω, ἐμβαλλω). Like Ἐκκᾰλεω, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("προβαλλω", 4, "~~α~λω", like Ἐκκᾰλεω;
    stem lemma: "~~α~λ- like βᾰπτῐζω";
    stem imperfect: "~ε~α~λ- like ἀειρω";
    stem future_ind_act_1_sg: "~~α~- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~ε~α~- like ἀνᾰγω";
    stem aorist_subj_act_1_sg: "~~α~- like ἀπειπον";
    stem perfect_ind_act_1_sg: "~~εβ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~εβ~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~~εβ~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Φῡρω: 4 words (σῡρω, τῡφω, φῡρω, ἀθῡρω). Like Ποιμαινω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φῡρω", 4, "~ῡ~ω", like Ποιμαινω;
    stem lemma: "~ῡ~- like βουλευω";
    stem imperfect: "~ῡ~- like βουλευω";
    stem future_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~θην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~σ- like ἐχω";
    stem pass: "~ῠ~θ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠ~- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ῠ~- like πορσῡνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    // Δηλεομαι: 4 words (δηλεομαι, μῑμεομαι, δῐηγεομαι, ὑφηγεομαι). Like Βουλομαι, except in 37 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 sg, ….
    conjugation!("δηλεομαι", 4, "~εομαι", like Βουλομαι;
    stem future_ind_act_1_sg: "~ησ- like εἰσερχομαι";
    stem pass_: "~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ἑπομαι";
    stem pluperfect: "~η- like ποιεω";
    ind_act_1: "~εομαι", _, _;
    ind_mid_1: "~ουμαι", _, "~ουμεθᾰ";
    ind_mid_2: "~ει|~ῃ", _, _;
    ind_mid_3: _, "~εισθον", _;
    ind_pass_2: "~ει", "~εισθον", "~εισθε";
    ind_pass_3: "~ειται", "~εισθον", "~ουνται";
    present_imperative_mid_2: _, "~εισθον", "~εισθε";
    present_imperative_mid_3: "~εισθω", _, "~εισθων";
    present_imperative_pass_2: _, "~εισθον", "~εισθε";
    present_imperative_pass_3: _, "~εισθων", "~εισθων";
    imperfect_mid_1: "ἐ~ουμην", _, "ἐ~ουμεθᾰ";
    imperfect_mid_2: _, "ἐ~εισθον", _;
    imperfect_mid_3: "ἐ~ειτο", _, "ἐ~ουντο";
    imperfect_pass_2: _, _, "ἐ~εισθε";
    imperfect_pass_3: _, "ἐ~εισθην", _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_subj_mid_3: _, _, "%ε~ημένοι ὦσῐ|%ε~ημένοι ὦσῐν";
    perfect_subj_pass_3: _, _, "%ε~ημένοι ὦσῐ";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~εισθαι";
    participle_pres: _, _, "~ουμενος";
    ),
    // Φρᾰζω: 3 words (φρᾰζω, θαυμᾰζω, χειμᾰζω). Like Πειρᾰζω, except in 5 cells: pluperfect_pass_1 sg, pluperfect_pass_2 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("φρᾰζω", 3, "~ζω", like Πειρᾰζω;
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ἐργω: 3 words (ἐργω, εἰργω, κᾰτειργω). Like Ληγω, except in 61 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐργω", 3, "~γω", like Ληγω;
    stem lemma: "~γ- like βουλευω";
    stem imperfect: "~γ- like ἀειρω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~χθην- like ἐλπω";
    stem perfect_ind_mid_1_sg: "~- like ἀνᾰγω";
    stem perfect_ind_mid_2_sg: "~- like πᾰρᾰλλᾰσσω";
    stem pluperfect: "~- like ἐπευχομαι";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Εὐλαβεομαι: 3 words (πλουτοκρᾰτεομαι, δημοκρᾰτεομαι, εὐλαβεομαι). Like Λᾰγοθηρεω, except in 24 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_act_3 du, ….
    conjugation!("εὐλαβεομαι", 3, "~ᾰ~εομαι", like Λᾰγοθηρεω;
    stem imperfect: "~ᾰ~- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ηθην- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~η- like χρημᾰτῐζω";
    stem pluperfect_act: "~ᾰ~ηκ- like χρημᾰτῐζω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    ),
    // Ἱζω: 3 words (ἑλληνῐζω, ἀφῠπνῐζω, ῥωμᾱϊζω). Like Λογῐζομαι, except in 68 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἱζω", 3, "~ζω", like Λογῐζομαι;
    stem lemma: "~ζ- like βουλευω";
    stem imperfect: "~ζ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~σ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~σ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like πεμπω";
    stem perfect_ind_mid_2_sg: "~- like σῠνᾰρπᾰζω";
    stem pluperfect_act: "~κε- like ἱζω";
    stem pluperfect: "~- like ἱζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "~σμαι", _, _;
    perfect_ind_mid_3: "~σται", derived, _;
    perfect_ind_pass_1: _, _, "~σμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "~σμένοι ὦμεν";
    perfect_subj_mid_2: "~σμένος ᾖς", "~σμένω ἦτον", "~σμένοι ἦτε";
    perfect_subj_mid_3: "~σμένος ᾖ", _, "~σμένοι ὦσῐ|~σμένοι ὦσῐν";
    perfect_subj_pass_1: "~σμένος ὦ", _, _;
    perfect_subj_pass_3: _, _, "~σμένοι ὦσῐ";
    perfect_opt_mid_1: "~σμένος εἴην", _, "~σμένοι εἴημεν";
    perfect_opt_mid_2: "~σμένος εἴης", "~σμένω εἴητον", "~σμένοι εἴητε";
    perfect_opt_mid_3: "~σμένος εἴη", "~σμένω εἰήτην", "~σμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, derived;
    pluperfect_pass_2: derived, derived, derived;
    pluperfect_pass_3: derived, derived, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "~σμενος";
    ),
    // Γρᾰφω: 3 words (γρᾰφω, ἐρεφω, γλῠφω). Like Θρῠπτω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("γρᾰφω", 3, "~φω", like Θρῠπτω;
    stem lemma: "~φ- like ἐχω";
    stem imperfect: "~φ- like ἐχω";
    stem future_ind_act_1_sg: "~ψ- like ἀπαιτεω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~- like πρεπω";
    stem pluperfect_act: "~φειν- like ποιεω";
    stem pluperfect: "~- like πρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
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
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ἡγεομαι: 3 words (ἡγεομαι, νεομαι, εὐνομεομαι). Like Δηλεομαι, except in 44 cells: ind_mid_2 sg, ind_pass_2 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_2 du, ….
    conjugation!("ἡγεομαι", 3, "~εομαι", like Δηλεομαι;
    stem imperfect: "~- like ἡγεομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~ησ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ηθην- like ἐλπω";
    stem perfect_ind_mid_1_sg: "~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~η- like εὐλογεω";
    ind_mid_2: "~ει", _, _;
    ind_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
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
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Πῑαινω: 3 words (μᾰραινω, πημαινω, πῑαινω). Like Περαινω, except in 37 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πῑαινω", 3, "~αινω", like Περαινω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem imperfect: "~αιν- like ποιμαινω";
    stem future_ind_act_1_sg: "~ᾰν- like λογῐζομαι";
    stem aorist_ind_act_1_sg: "~ᾱν- like ἐχω";
    stem aorist_subj_act_1_sg: "~ᾱν- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Ἀνᾰζω: 3 words (ζω, ἀποζω, ἀνᾰζω). Like Περιειμι, except in 32 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀνᾰζω", 3, "~ω", like Περιειμι;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
    ind_act_1: "~ω", _, "~ωμεν";
    ind_act_2: "~ῃς", "~ητον", _;
    ind_act_3: "~ῃ", _, "~ωσῐ|~ωσῐν";
    subj_act_3: _, _, "~ωσῐ|~ωσῐν";
    opt_act_1: "~ῳην|~ῳμῐ", _, "~ῳμεν|~ῳημεν";
    opt_act_2: "~ῳης|~ῳς", "~ῳτον|~ῳητον", "~ῳτε|~ῳητε";
    opt_act_3: "~ῳη|~ῳ", "~ῳτην|~ῳητην", "~ῳεν|~ῳησᾰν";
    present_imperative_act_2: "~η", _, "~ητε";
    present_imperative_act_3: _, _, "~ωντων";
    imperfect_act_1: "ἐ~ων", _, "ἐ~ωμεν";
    imperfect_act_2: "ἐ~ης", "ἐ~ητον", "ἐ~ητε";
    imperfect_act_3: "ἐ~η", _, "ἐ~ων";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    infinitive_pres: "~ην", _, _;
    ),
    // Πλᾰναω: 3 words (δαμναω, πλᾰναω, γαναω). Like Πῠρσαινω, except in 102 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("πλᾰναω", 3, "~ναω", like Πῠρσαινω;
    stem imperfect: "~ν- like φοιτᾰω";
    stem future_ind_act_1_sg: "~γησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~νησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~νηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~νησ- like ἐχω";
    stem pass: "~νηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~νηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~νη- like ἐχω";
    stem perfect_ind_mid_2_sg: "~νη- like ποιεω";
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
    subj_act_1: "~νω", _, "~νωμεν";
    subj_act_2: "~νᾳς", _, _;
    subj_act_3: "~νᾳ", "~νᾱτον", "~νωσῐ";
    subj_mid_1: _, _, "~νωμεθᾰ";
    subj_mid_2: _, "~νᾱσθον", _;
    subj_mid_3: "~νᾱται", _, "~νωνται";
    subj_pass_1: "~νωμαι", _, _;
    subj_pass_2: _, _, "~νᾱσθε";
    opt_act_1: "~νῳην", _, "~νῳμεν";
    opt_act_2: "~νῳης", "~νῳτον", "~νῳτε";
    opt_act_3: "~νῳη", "~νῳτην", "~νῳεν";
    opt_mid_1: "~νῳμην", _, "~νῳμεθᾰ";
    opt_mid_2: "~νῳο", "~νῳσθον", "~νῳσθε";
    opt_mid_3: "~νῳτο", "~νῳσθην", "~νῳντο";
    present_imperative_act_2: "~νᾱ", _, "~νᾱτε";
    present_imperative_act_3: _, _, "~νωντων";
    present_imperative_mid_2: "~νω", "~νᾱσθον", "~νᾱσθε";
    present_imperative_mid_3: _, _, "~νᾱσθων";
    present_imperative_pass_2: _, "~νᾱσθον", "~νᾱσθε";
    present_imperative_pass_3: "~νᾱσθω", "~νᾱσθων", "~νᾱσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_pres: "~νᾱν", _, "~νᾱσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "~νων", _, "~νωμενος";
    ),
    // Ἐπῐτῐθημῐ: 3 words (ἐπῐτῐθημῐ, συνεπῐτῐθημῐ, ξυνεπῐτῐθημῐ). Like Νεμω, except in 67 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπῐτῐθημῐ", 3, "~ῐτῐ~ημῐ", like Νεμω;
    stem lemma: "~ῐ%ῐ~- like ἐπῐτῐθημῐ";
    stem imperfect: "~ε%ῐ~- like ἀφῑημῐ";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ποιεω";
    stem pass_: "~ῐ%ε~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~- like ἐπῐτῐθημῐ";
    stem aorist_subj_act_1_sg: "~ῐ~- like ἐπῐτῐθημῐ";
    stem perfect_ind_act_1_sg: "~ῐ%ε~εικ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῐ%ε~ει- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῐ%ε~ει- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Κῠβισταω: 3 words (μεριμναω, κῠβισταω, λιστραω). Like Ποιμαινω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κῠβισταω", 3, "~ι~αω", like Ποιμαινω;
    stem lemma: "~ῐ~- like φοιτᾰω";
    stem imperfect: "~ῐ~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῐ~η- like βουλευω";
    stem perfect_ind_mid_2_sg: "~ῐ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_3: _, derived, _;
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
    // Φλῡω: 3 words (πτῡω, μῡω, φλῡω). Like Λῡω, except in 69 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, ….
    conjugation!("φλῡω", 3, "~ῡω", like Λῡω;
    stem future_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσ- like ποιεω";
    stem perfect_ind_act_1_sg: "~εμῡκ- like πεμπω";
    stem perfect_ind_mid_2_sg: "~εμῡ- like εὐλογεω";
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
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_1: "~εμῡμαι", _, _;
    perfect_ind_mid_3: "~εμῡται", derived, _;
    perfect_ind_pass_1: _, _, "~εμῡμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_1: _, _, "~εμῡμένοι ὦμεν";
    perfect_subj_mid_2: "~εμῡμένος ᾖς", "~εμῡμένω ἦτον", "~εμῡμένοι ἦτε";
    perfect_subj_mid_3: "~εμῡμένος ᾖ", _, "~εμῡμένοι ὦσῐ";
    perfect_subj_pass_1: "~εμῡμένος ὦ", _, _;
    perfect_opt_mid_1: "~εμῡμένος εἴην", _, "~εμῡμένοι εἴημεν";
    perfect_opt_mid_2: "~εμῡμένος εἴης", "~εμῡμένω εἴητον", "~εμῡμένοι εἴητε";
    perfect_opt_mid_3: "~εμῡμένος εἴη", "~εμῡμένω εἰήτην", "~εμῡμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἐ~εμῠκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "~εμῡσομαι", _, _;
    future_perfect_ind_mid_3: _, "~εμῡσεσθον", _;
    future_perfect_ind_pass_1: _, _, "~εμῡσομεθᾰ";
    future_perfect_ind_pass_2: "~εμῡσῃ", "~εμῡσεσθον", "~εμῡσεσθε";
    future_perfect_ind_pass_3: "~εμῡσεται", "~εμῡσεσθον", "~εμῡσονται";
    future_perfect_opt_pass_1: "~εμῡσοιμην", _, "~εμῡσοιμεθᾰ";
    future_perfect_opt_pass_2: "~εμῡσοιο", "~εμῡσοισθον", "~εμῡσοισθε";
    future_perfect_opt_pass_3: "~εμῡσοιτο", "~εμῡσοισθην", "~εμῡσοιντο";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "~εμῡσεσθαι";
    participle_perf: _, _, "~εμῡμενος";
    participle_futp: _, _, "~εμῡσομενος";
    ),
    // Ἐπευχομαι: 3 words (προσευχομαι, ἀπευχομαι, ἐπευχομαι). Like Μαχομαι, except in 60 cells: ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_3 du, subj_pass_1 sg, subj_pass_1 pl, ….
    conjugation!("ἐπευχομαι", 3, "~ε~χομαι", like Μαχομαι;
    stem lemma: "~ε~χ- like σῑνομαι";
    stem imperfect: "~η~χ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ε~ξ- like εἰσερχομαι";
    stem aorist_ind_act_1_sg: "~η~ξ- like μηκᾰομαι";
    stem aorist_subj_act_1_sg: "~ε~ξ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~η~- like ἀνᾰγω";
    stem perfect_ind_mid_2_sg: "~η~- like πᾰρᾰλλᾰσσω";
    stem pluperfect: "~η~- like ἐπευχομαι";
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κᾰθελκω: 3 words (ἀφελκω, κᾰθελκω, ἐφελκω). Like Νεμω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κᾰθελκω", 3, "~~κω", like Νεμω;
    stem lemma: "~~κ- like βουλευω";
    stem imperfect: "~ι~κ- like ἐλπω";
    stem future_ind_act_1_sg: "~~ξ- like ἀπαιτεω";
    stem pass_: "~~κυσθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ι~κυσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ι~κυσθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~κ- like ἐφελκω";
    stem pass: "~ι~κυσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ι~κῠκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ι~κῠ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ι~κῠ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Θλῑβω: 3 words (τρῑβω, θλῑβω, φλῑβω). Like Βουλευω, except in 84 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("θλῑβω", 3, "~ῑβω", like Βουλευω;
    stem lemma: "~ῑβ- like βουλευω";
    stem imperfect: "~ῑβ- like βουλευω";
    stem future_ind_act_1_sg: "~ιψ- like ποιεω";
    stem pass_: "~ῐβησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ιψ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ιφθην- like ποιεω";
    stem pass: "~ιφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐφ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῑ- like πρεπω";
    stem perfect_ind_mid_2_sg: "~ῑ- like θρῠπτω";
    stem pluperfect_act: "~ῐφ- like χρημᾰτῐζω";
    stem pluperfect: "~ῐ- like πρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    aorist_opt_act_2: "~ιψειᾰς|~ιψαις", _, _;
    aorist_opt_act_3: "~ιψειε|~ιψειεν|~ιψαι", _, "~ιψειᾰν|~ιψαιεν";
    aorist_opt_mid_1: "~ιψαιμην", _, _;
    aorist_imperative_act_2: "~ῑψον", _, "~ιψᾰτε";
    aorist_imperative_act_3: _, _, "~ιψᾰντων";
    aorist_imperative_mid_2: "~ῑψαι", "~ιψᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ιψᾰσθων";
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑψαι", _, _;
    infinitive_perf: _, _, derived;
    participle_aor: "~ιψᾱς", "~ιψᾰμενος", _;
    ),
    // Κᾰτεχω: 3 words (μετεχω, κᾰτεχω, ἀντεχω). Like Πῠρσαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κᾰτεχω", 3, "~τεχω", like Πῠρσαινω;
    stem lemma: "~τεχ- like βουλευω";
    stem imperfect: "~τειχ- like ἐλπω";
    stem future_ind_act_1_sg: "~θεξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~τεσχ- like ἀνᾰλᾰμβᾰνω";
    stem aorist_subj_act_1_sg: "~τᾰσχ- like ἀπειπον";
    stem perfect_ind_act_1_sg: "~τεσχηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~τεσχη- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~τεσχη- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Σῠνιστημῐ: 3 words (σῠνιστημῐ, ξῠνιστημῐ, ὀνινημῐ). Like Περῐτρεχω, except in 34 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("σῠνιστημῐ", 3, "~νι~ημῐ", like Περῐτρεχω;
    stem lemma: "~νι~- like σῠνιστημῐ";
    stem imperfect: "~νῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~νε~- like σῠνιστημῐ";
    stem aorist_ind_pass_1_sg: "~νε~ᾰθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~- like σῠνιστημῐ";
    stem pass: "~~ᾰθ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~νε~ηκ- like πεμπω";
    stem pluperfect_act: "~νει~ηκ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    ),
    // Ἰαινω: 3 words (ἰαινω, σαιρω, ἐναιρω). Like Ἐπαιρω, except in 85 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_act_1 sg, ….
    conjugation!("ἰαινω", 3, "~αι~ω", like Ἐπαιρω;
    stem imperfect: "~αι~- like ἀειρω";
    stem aorist_ind_act_1_sg: "~η~- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~α~θην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~α~θ- like ἐχω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_2: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_1: derived, _, _;
    perfect_ind_mid_2: derived, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_act_3: _, derived, derived;
    perfect_subj_mid_1: _, _, derived;
    perfect_subj_mid_2: derived, derived, derived;
    perfect_subj_mid_3: derived, _, derived;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_fut: derived, _, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Ἀφῐστημῐ: 3 words (ἐφῐστημῐ, ἀφῐστημῐ, ὑφῐστημῐ).
    conjugation!("ἀφῐστημῐ", 3, "~φῐ~ημῐ";
    stem imperfect: "~φῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~πο~ησ- like ποιεω";
    stem pass_: "~πο~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~πε~- like ἐφῐστημῐ";
    stem aorist_ind_pass_1_sg: "~πε~ᾰθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~πο~- like ἐφῐστημῐ";
    stem pass: "~πο~ᾰθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~φε~- like ἐφῐστημῐ";
    stem perfect_ind_mid_2_sg: "~φε~ᾰ- like εὐλογεω";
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
    subj_mid_1: _, _, "~φῐ~ωμεθᾰ";
    subj_mid_2: _, "~φῐ~ησθον", _;
    subj_mid_3: "~φῐ~ηται", _, "~φῐ~ωνται";
    subj_pass_1: "~φῐ~ωμαι", _, _;
    subj_pass_2: _, _, "~φῐ~ησθε";
    opt_act_1: "~φῐ~αιην", _, "~φῐ~αιμεν|~φῐ~αιημεν";
    opt_act_2: "~φῐ~αιης", "~φῐ~αιτον|~φῐ~αιητον", "~φῐ~αιτε|~φῐ~αιητε";
    opt_act_3: "~φῐ~αιη", "~φῐ~αιτην|~φῐ~αιητην", "~φῐ~αιεν|~φῐ~αιησᾰν";
    opt_mid_1: "~φῐ~αιμην", _, "~φῐ~αιμεθᾰ";
    opt_mid_2: "~φῐ~αιο", "~φῐ~αισθον", "~φῐ~αισθε";
    opt_mid_3: "~φῐ~αιτο", "~φῐ~αισθην", "~φῐ~αιντο";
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
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "~φε~ᾰμαι", _, _;
    perfect_ind_mid_3: "~φε~ᾰται", derived, _;
    perfect_ind_pass_1: _, _, "~φε~ᾰμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "~φε~ᾰμένοι ὦμεν";
    perfect_subj_mid_2: "~φε~ᾰμένος ᾖς", "~φε~ᾰμένω ἦτον", "~φε~ᾰμένοι ἦτε";
    perfect_subj_mid_3: "~φε~ᾰμένος ᾖ", _, "~φε~ᾰμένοι ὦσῐ|~φε~ᾰμένοι ὦσῐν";
    perfect_subj_pass_1: "~φε~ᾰμένος ὦ", _, _;
    perfect_opt_mid_1: "~φε~ᾰμένος εἴην", _, "~φε~ᾰμένοι εἴημεν";
    perfect_opt_mid_2: "~φε~ᾰμένος εἴης", "~φε~ᾰμένω εἴητον", "~φε~ᾰμένοι εἴητε";
    perfect_opt_mid_3: "~φε~ᾰμένος εἴη", "~φε~ᾰμένω εἰήτην", "~φε~ᾰμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~φε~ηκειν", _, _;
    future_perfect_ind_act_1: "~φε~ηξω", _, "~φε~ηξομεν";
    future_perfect_ind_act_2: "~φε~ηξεις", "~φε~ηξετον", "~φε~ηξετε";
    future_perfect_ind_act_3: "~φε~ηξει", _, "~φε~ηξουσῐ|~φε~ηξουσῐν";
    future_perfect_ind_mid_1: "~φε~ηξομαι", _, _;
    future_perfect_ind_mid_2: "~φε~ηξῃ|~φε~ηξει", _, _;
    future_perfect_ind_mid_3: _, "~φε~ηξεσθον", _;
    future_perfect_ind_pass_1: _, _, "~φε~ηξομεθᾰ";
    future_perfect_ind_pass_2: _, "~φε~ηξεσθον", "~φε~ηξεσθε";
    future_perfect_ind_pass_3: "~φε~ηξεται", "~φε~ηξεσθον", "~φε~ηξονται";
    future_perfect_opt_act_1: "~φε~ηξοιμῐ", _, "~φε~ηξοιμεν";
    future_perfect_opt_act_2: "~φε~ηξοις", "~φε~ηξοιτον", "~φε~ηξοιτε";
    future_perfect_opt_act_3: "~φε~ηξοι", "~φε~ηξοιτην", "~φε~ηξοιεν";
    future_perfect_opt_pass_1: "~φε~ηξοιμην", _, "~φε~ηξοιμεθᾰ";
    future_perfect_opt_pass_2: "~φε~ηξοιο", "~φε~ηξοισθον", "~φε~ηξοισθε";
    future_perfect_opt_pass_3: "~φε~ηξοιτο", "~φε~ηξοισθην", "~φε~ηξοιντο";
    infinitive_pres: "~φῐ~ᾰναι", _, "~φῐ~ᾰσθαι";
    infinitive_perf: _, _, derived;
    infinitive_futp: "~φε~ηξειν", _, "~φε~ηξεσθαι";
    participle_pres: "~φῐ~ᾱς", _, "~φῐ~ᾰμενος";
    participle_perf: _, _, "~φε~ᾰμενος";
    participle_futp: "~φε~ηξων", _, "~φε~ηξομενος";
    ),
    // Δρᾰσσομαι: 3 words (πλῐσσομαι, δρᾰσσομαι, μῠσσομαι). Like Λλῡμῐ, except in 63 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ….
    conjugation!("δρᾰσσομαι", 3, "~σσομαι", like Λλῡμῐ;
    stem future_ind_act_1_sg: "~ξ- like εἰσερχομαι";
    stem aorist_ind_act_1_sg: "~ξ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ξ- like ἑπομαι";
    stem perfect_ind_mid_2_sg: "~- like δῐωκω";
    ind_act_1: "~σσομαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "~σσομαι", _, "~σσομεθᾰ";
    ind_mid_2: "~σσῃ|~σσει", _, _;
    ind_mid_3: _, "~σσεσθον", _;
    subj_mid_1: "~σσωμαι", _, "~σσωμεθᾰ";
    subj_mid_2: "~σσῃ", "~σσησθον", _;
    subj_mid_3: "~σσηται", _, "~σσωνται";
    opt_mid_1: "~σσοιμην", _, "~σσοιμεθᾰ";
    opt_mid_2: "~σσοιο", "~σσοισθον", "~σσοισθε";
    opt_mid_3: "~σσοιτο", "~σσοισθην", "~σσοιντο";
    present_imperative_mid_2: "~σσου", "~σσεσθον", "~σσεσθε";
    present_imperative_mid_3: "~σσεσθω", _, "~σσεσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: "ἐ~σσομην", _, "ἐ~σσομεθᾰ";
    imperfect_mid_2: "ἐ~σσου", "ἐ~σσεσθον", _;
    imperfect_mid_3: "ἐ~σσετο", _, "ἐ~σσοντο";
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "%ε~γμαι", _, _;
    perfect_ind_mid_3: "%ε~κται", derived, _;
    perfect_ind_pass_1: _, _, "%ε~γμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "%ε~γμένοι ὦμεν";
    perfect_subj_mid_2: "%ε~γμένος ᾖς", "%ε~γμένω ἦτον", "%ε~γμένοι ἦτε";
    perfect_subj_mid_3: "%ε~γμένος ᾖ", _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    perfect_subj_pass_1: "%ε~γμένος ὦ", _, _;
    perfect_opt_mid_1: "%ε~γμένος εἴην", _, "%ε~γμένοι εἴημεν";
    perfect_opt_mid_2: "%ε~γμένος εἴης", "%ε~γμένω εἴητον", "%ε~γμένοι εἴητε";
    perfect_opt_mid_3: "%ε~γμένος εἴη", "%ε~γμένω εἰήτην", "%ε~γμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "%ε~γμενος";
    ),
    // Πᾰρᾰκᾰλεω: 3 words (πᾰρᾰκᾰλεω, ἀνᾰκᾰλεω, κᾰτᾰκᾰλεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πᾰρᾰκᾰλεω", 3, "~ᾰκᾰ~εω", like Πεμπω;
    stem lemma: "~ᾰκᾰ~- like ποιεω";
    stem imperfect: "~εκᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ᾰκᾰ~- like χρημᾰτῐζω";
    stem pass_: "~ᾰκεκ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εκᾰ~εσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~εκ~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰκᾰ~εσ- like ποιεω";
    stem pass: "~ᾰκ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰκεκ~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ᾰκεκ~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ᾰκεκ~η- like εὐλογεω";
    stem pluperfect_act: "~εκεκ~ηκ- like εὐλογεω";
    stem pluperfect: "~εκεκ~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἐξαιρω: 3 words (κᾰταιρω, ἀνταιρω, ἐξαιρω). Like Ἐπαιρω, except in 22 cells: aorist_subj_act_1 sg, aorist_subj_act_2 sg, aorist_subj_act_2 du, aorist_subj_act_3 sg, aorist_subj_act_3 pl, aorist_subj_mid_1 pl, ….
    conjugation!("ἐξαιρω", 3, "~αι~ω", like Ἐπαιρω;
    aorist_subj_act_1: "~α~ω", _, _;
    aorist_subj_act_2: "~α~ῃς", "~α~ητον", _;
    aorist_subj_act_3: "~α~ῃ", _, "~α~ωσῐ|~α~ωσῐν";
    aorist_subj_mid_1: _, _, "~α~ωμεθᾰ";
    aorist_subj_mid_2: _, "~α~ησθον", _;
    aorist_opt_act_1: "~α~αιμῐ", _, "~α~αιμεν";
    aorist_opt_act_2: "~α~ειᾰς|~α~αις", _, _;
    aorist_opt_act_3: "~α~ειε|~α~ειεν|~α~αι", _, "~α~ειᾰν|~α~αιεν";
    aorist_opt_mid_1: "~α~αιμην", _, _;
    aorist_imperative_act_2: "~α~ον", _, "~α~ᾰτε";
    aorist_imperative_act_3: _, _, "~α~ᾰντων";
    aorist_imperative_mid_2: "~α~αι", "~α~ᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~α~ᾰσθων";
    infinitive_aor: "~ᾱ~αι", _, _;
    participle_aor: "~α~ᾱς", "~α~ᾰμενος", _;
    ),
    // Ἀντᾰνᾰλῡω: 3 words (ἀντᾰνᾰλῡω, δῐᾰλῡω, κᾰτᾰλῡω). Like Πεμπω, except in 85 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀντᾰνᾰλῡω", 3, "~ᾰ~ῡω", like Πεμπω;
    stem lemma: "~ᾰ~ῡ- like βουλευω";
    stem imperfect: "~ε~ῡ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰ~ῡσ- like ποιεω";
    stem pass_: "~ᾰ~ῠθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~ῡσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ε~ῠθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ῡσ- like ποιεω";
    stem pass: "~ᾰ~ῠθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ελῠκ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ᾰ~ελῠ- like εὐλογεω";
    stem pluperfect_act: "~ε~ελῠκ- like εὐλογεω";
    stem pluperfect: "~ε~ελῠ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "~ᾰ~ελῠμαι", _, _;
    perfect_ind_mid_3: "~ᾰ~ελῠται", derived, _;
    perfect_ind_pass_1: _, _, "~ᾰ~ελῠμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "~ᾰ~ελῠμένοι ὦμεν";
    perfect_subj_mid_2: "~ᾰ~ελῠμένος ᾖς", "~ᾰ~ελῠμένω ἦτον", "~ᾰ~ελῠμένοι ἦτε";
    perfect_subj_mid_3: "~ᾰ~ελῠμένος ᾖ", _, "~ᾰ~ελῠμένοι ὦσῐ|~ᾰ~ελῠμένοι ὦσῐν";
    perfect_subj_pass_1: "~ᾰ~ελῠμένος ὦ", _, _;
    perfect_opt_mid_1: "~ᾰ~ελῠμένος εἴην", _, "~ᾰ~ελῠμένοι εἴημεν";
    perfect_opt_mid_2: "~ᾰ~ελῠμένος εἴης", "~ᾰ~ελῠμένω εἴητον", "~ᾰ~ελῠμένοι εἴητε";
    perfect_opt_mid_3: "~ᾰ~ελῠμένος εἴη", "~ᾰ~ελῠμένω εἰήτην", "~ᾰ~ελῠμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "~ᾰ~ελῡσομαι", _, _;
    future_perfect_ind_mid_2: "~ᾰ~ελῡσῃ|~ᾰ~ελῡσει", _, _;
    future_perfect_ind_mid_3: _, "~ᾰ~ελῡσεσθον", _;
    future_perfect_ind_pass_1: _, _, "~ᾰ~ελῡσομεθᾰ";
    future_perfect_ind_pass_2: _, "~ᾰ~ελῡσεσθον", "~ᾰ~ελῡσεσθε";
    future_perfect_ind_pass_3: "~ᾰ~ελῡσεται", "~ᾰ~ελῡσεσθον", "~ᾰ~ελῡσονται";
    future_perfect_opt_pass_1: "~ᾰ~ελῡσοιμην", _, "~ᾰ~ελῡσοιμεθᾰ";
    future_perfect_opt_pass_2: "~ᾰ~ελῡσοιο", "~ᾰ~ελῡσοισθον", "~ᾰ~ελῡσοισθε";
    future_perfect_opt_pass_3: "~ᾰ~ελῡσοιτο", "~ᾰ~ελῡσοισθην", "~ᾰ~ελῡσοιντο";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "~ᾰ~ελῡσεσθαι";
    participle_perf: _, _, "~ᾰ~ελῠμενος";
    participle_futp: _, _, "~ᾰ~ελῡσομενος";
    ),
    // Ἁμᾰρτᾰνω: 3 words (ἁμᾰρτᾰνω, ἀφᾰμᾰρτᾰνω, ἀνᾰβλᾰστᾰνω). Like Ἰαινω, except in 31 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἁμᾰρτᾰνω", 3, "~ᾰ~ᾰνω", like Ἰαινω;
    stem lemma: "~ᾰ~ᾰν- like ἐχω";
    stem imperfect: "~η~ᾰν- like ἀειρω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἀπαιτεω";
    stem pass_: "~ᾰ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~η~- like ἀνᾰγω";
    stem aorist_ind_pass_1_sg: "~η~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~- like ἁμᾰρτᾰνω";
    stem pass: "~ᾰ~ηθ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Κολᾰπτω: 3 words (κλεπτω, κᾰλῠπτω, κολᾰπτω). Like Θρῠπτω, except in 15 cells: perfect_ind_act_1 pl, perfect_ind_act_2 du, perfect_ind_mid_3 pl, perfect_subj_act_3 du, perfect_opt_act_1 sg, perfect_opt_act_1 pl, ….
    conjugation!("κολᾰπτω", 3, "~πτω", like Θρῠπτω;
    stem pass_: "~φθησ- like ποιεω";
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~πᾰται";
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    ),
    // Ἀντῐκᾰθῐστημῐ: 3 words (ἐγκᾰθῐστημῐ, μεθῐστημῐ, ἀντῐκᾰθῐστημῐ). Like Ἰαινω, except in 34 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀντῐκᾰθῐστημῐ", 3, "~θῐ~ημῐ", like Ἰαινω;
    stem lemma: "~θῐ~- like σῠνιστημῐ";
    stem imperfect: "~θῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~τᾰ~ησ- like ποιεω";
    stem pass_: "~τᾰ~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~τε~- like ἐφῐστημῐ";
    stem aorist_ind_pass_1_sg: "~τε~ᾰθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~τᾰ~ησ- like ἐχω";
    stem pass: "~τᾰ~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~θε~ηκ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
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
    perfect_ind_act_3: _, derived, _;
    ),
    // Ἀντελπῐζω: 3 words (προετοιμᾰζω, ἐξετᾰζω, ἀντελπῐζω). Like Ἐνᾰττῐκῐζω, except in 27 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀντελπῐζω", 3, "~ε~ζω", like Ἐνᾰττῐκῐζω;
    stem lemma: "~ε~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~ε~- like λογῐζομαι";
    stem pass_: "~ε~σθησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ε~σ- like ποιεω";
    stem pass: "~ε~σθ- like ποιεω";
    stem pluperfect_act: "~η~κ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Σῠναιρεω: 3 words (κᾰθαιρεω, σῠναιρεω, ξῠναιρεω). Like Ἀναιρεω, except in 30 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_2 sg, future_ind_pass_3 du, aorist_ind_act_2 pl, ….
    conjugation!("σῠναιρεω", 3, "~αιρεω", like Ἀναιρεω;
    stem future_ind_act_1_sg: "~ελ- like χρημᾰτῐζω";
    stem aorist_ind_act_1_sg: "~ειλ- like ἀνᾰλᾰμβᾰνω";
    stem aorist_subj_act_1_sg: "~ελ- like ἀνᾰγω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_2: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_act_2: _, _, derived;
    aorist_ind_act_3: _, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_1: _, _, derived;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, derived;
    aorist_opt_act_2: _, derived, derived;
    aorist_opt_act_3: _, derived, _;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_act_2: _, derived, _;
    aorist_imperative_act_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    ),
    // Σταθμαω: 3 words (χαλαω, καθοραω, σταθμαω). Like Ὑπᾰνᾰχωρεω, except in 73 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σταθμαω", 3, "~α~αω", like Ὑπᾰνᾰχωρεω;
    stem lemma: "~ᾰ~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass_: "~ᾰ~ησθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ησθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass: "~ᾰ~ησθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~η- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~ᾰ~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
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
    // Κνᾰω: 3 words (βοᾰω, τρῠγᾰω, κνᾰω). Like Χραω, except in 95 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_2 pl, ind_act_3 sg, ….
    conjugation!("κνᾰω", 3, "~ᾰω", like Χραω;
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem pass_: "~ησθησ- like ποιεω";
    stem pass: "~ησθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~η- like χρημᾰτῐζω";
    stem pluperfect_act: "~ηκ- like χρημᾰτῐζω";
    ind_act_1: "~ᾰω|~ω", _, "~ᾰομεν|~ωμεν";
    ind_act_2: "~ᾰεις|~ᾳς", "~ᾰετον|~ᾱτον", "~ᾰετε|~ᾱτε";
    ind_act_3: "~ᾰει|~ᾳ", _, "~ᾰουσῐ|~ᾰουσῐν|~ωσῐ|~ωσῐν";
    ind_mid_1: "~ᾰομαι|~ωμαι", _, "~ᾰομεθᾰ|~ωμεθᾰ";
    ind_mid_2: "~ᾰῃ|~ᾰει|~ᾳ", "~ᾰεσθον|~ᾱσθον", "~ᾰεσθε|~ᾱσθε";
    ind_mid_3: "~ᾰεται|~ᾱται", derived, "~ᾰονται|~ωνται";
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: "~ᾰω|~ω", _, "~ᾰωμεν|~ωμεν";
    subj_act_2: "~ᾰῃς|~ᾳς", "~ᾰητον|~ᾱτον", "~ᾰητε|~ᾱτε";
    subj_act_3: "~ᾰῃ|~ᾳ", derived, "~ᾰωσῐ|~ᾰωσῐν|~ωσῐ|~ωσῐν";
    subj_mid_1: "~ᾰωμαι|~ωμαι", _, "~ᾰωμεθᾰ|~ωμεθᾰ";
    subj_mid_2: _, "~ᾰησθον|~ᾱσθον", "~ᾰησθε|~ᾱσθε";
    subj_mid_3: "~ᾰηται|~ᾱται", _, "~ᾰωνται|~ωνται";
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, derived;
    opt_act_1: "~ᾰοιμῐ|~ῳην|~ῳμῐ", _, "~ᾰοιμεν|~ῳμεν|~ῳημεν";
    opt_act_2: "~ᾰοις|~ῳης|~ῳς", "~ᾰοιτον|~ῳτον|~ῳητον", "~ᾰοιτε|~ῳτε|~ῳητε";
    opt_act_3: "~ᾰοι|~ῳη|~ῳ", "~ᾰοιτην|~ῳτην|~ῳητην", "~ᾰοιεν|~ῳεν|~ῳησᾰν";
    opt_mid_1: "~ᾰοιμην|~ῳμην", _, "~ᾰοιμεθᾰ|~ῳμεθᾰ";
    opt_mid_2: "~ᾰοιο|~ῳο", "~ᾰοισθον|~ῳσθον", "~ᾰοισθε|~ῳσθε";
    opt_mid_3: "~ᾰοιτο|~ῳτο", "~ᾰοισθην|~ῳσθην", "~ᾰοιντο|~ῳντο";
    present_imperative_act_2: "~ᾰε|~ᾱ", _, derived;
    present_imperative_act_3: "~ᾰετω|~ᾱτω", "~ᾰετων|~ᾱτων", "~ᾰοντων|~ωντων";
    present_imperative_mid_2: "~ᾰου|~ω", derived, derived;
    present_imperative_mid_3: "~ᾰεσθω|~ᾱσθω", "~ᾰεσθων|~ᾱσθων", derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    infinitive_pres: "~ᾰειν|~ᾱν", "~ᾰεσθαι|~ᾱσθαι", derived;
    participle_pres: "~ᾰων|~ων", "~ᾰομενος|~ωμενος", derived;
    ),
    // Τρωγλοδῠτεω: 3 words (σῠνδεω, σῠμμᾰχεω, τρωγλοδῠτεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τρωγλοδῠτεω", 3, "~ῠ~εω", like Πεμπω;
    stem lemma: "~υ~- like τελεω";
    stem imperfect: "~υ~- like ποιεω";
    stem future_ind_act_1_sg: "~υ~ησ- like ἐχω";
    stem pass_: "~υ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~υ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~υ~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~υ~ησ- like ἐχω";
    stem pass: "~υ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~υ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~υ~η- like βουλευω";
    stem perfect_ind_mid_2_sg: "~υ~η- like ποιεω";
    stem pluperfect_act: "~υ~ηκειν- like ποιεω";
    stem pluperfect: "~υ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ρρεω: 3 words (ῥεω, ἐκρεω, ρρεω). Like Ὁμᾰρτεω, except in 69 cells: ind_mid_2 sg, imperfect_pass_2 du, imperfect_pass_2 pl, imperfect_pass_3 du, future_ind_act_3 du, future_ind_mid_3 du, ….
    conjugation!("ρρεω", 3, "~εω", like Ὁμᾰρτεω;
    stem future_ind_act_1_sg: "~ευσ- like ἐχω";
    stem pass_: "~ῠησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ευσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ευσ- like ἐχω";
    stem pass: "~ῠ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~υηκ- like στηρῐζω";
    ind_mid_2: "~εει", _, _;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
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
    infinitive_perf: _, derived, _;
    infinitive_futp: _, _, derived;
    participle_perf: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Σσῳζω: 3 words (ξῠσσῳζω, δῐᾰσῳζω, σσῳζω). Like Ληγω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σσῳζω", 3, "~σῳζω", like Ληγω;
    stem lemma: "~σῳζ- like βᾰπτῐζω";
    stem imperfect: "~ῳζ- like ἐχω";
    stem future_ind_act_1_sg: "~σωσ- like ἐχω";
    stem pass_: "~σωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ωσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ωθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~σωσ- like ἐχω";
    stem pass: "~σωθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~σεσωκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~σεσωσ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~σεσωσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    // Ρρηγνῡμῐ: 3 words (ῥηγνῡμῐ, ξῠρρηγνῡμῐ, ρρηγνῡμῐ). Like Πῠρσαινω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ρρηγνῡμῐ", 3, "~ηγνῡμῐ", like Πῠρσαινω;
    stem lemma: "~ηγν- like σβεννῡμῐ";
    stem imperfect: "~ηγν- like σβεννῡμῐ";
    stem future_ind_act_1_sg: "~ηξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ηξ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰγην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ηξ- like ἐχω";
    stem pass: "~ᾰγ- like σφᾰλλω";
    stem perfect_ind_act_1_sg: "~ωγ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ηρρη- like ἀνᾰγω";
    stem perfect_ind_mid_2_sg: "~ηρρη- like ἀνᾰγω";
    stem pluperfect: "~ηρρη- like ῥηγνῡμῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἐ~ωγειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Θρεομαι: 3 words (ὠνεομαι, θρεομαι, λογεομαι). Like Δηλεομαι, except in 47 cells: ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_3 du, subj_pass_1 sg, subj_pass_1 pl, ….
    conjugation!("θρεομαι", 3, "~εομαι", like Δηλεομαι;
    stem lemma: "~ε- like οἰομαι";
    stem imperfect: "~ε- like σῑνομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ὠνεομαι";
    stem pass: "~ηθ- like ἐρωτᾰω";
    stem perfect_ind_mid_1_sg: "~η- like ἐχω";
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_pass_2: derived, _, _;
    present_imperative_pass_3: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    future_perfect_ind_pass_1: derived, _, _;
    ),
    // Κηρῡσσω: 3 words (πῠρεσσω, κηρῡσσω, ἀλλᾰσσω). Like Τᾰσσω, except in 21 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_act_3 du, ….
    conjugation!("κηρῡσσω", 3, "~σσω", like Τᾰσσω;
    stem imperfect: "~σσ- like βουλευω";
    stem perfect_ind_act_1_sg: "~χ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~- like δῐωκω";
    stem pluperfect: "~- like δῐωκω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_3: _, _, "%ε~γμένοι ὦσῐ|%ε~γμένοι ὦσῐν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Σειρεω: 3 words (ἀρῐθμεω, σειρεω, ἐπῐχειρεω). Like Ὑπᾰνᾰχωρεω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σειρεω", 3, "~ῐ~εω", like Ὑπᾰνᾰχωρεω;
    stem lemma: "~ι~- like τελεω";
    stem future_ind_act_1_sg: "~ι~ησ- like ἐχω";
    stem pass_: "~ι~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ι~ησ- like ἐχω";
    stem pass: "~ι~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ε~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ε~η- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ε~η- like εὐλογεω";
    stem pluperfect: "~ε~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "~ε~ηκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Φᾰρμᾰσσω: 2 words (τᾰρᾰσσω, θωρησσω). Like Τᾰσσω, except in 61 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φᾰρμᾰσσω", 2, "~σσω", like Τᾰσσω;
    stem lemma: "~σσ- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like φᾰρμᾰσσω";
    stem aorist_subj_act_1_sg: "~ξ- like ἀπειπον";
    stem perfect_ind_mid_2_sg: "~- like δῐωκω";
    stem pluperfect: "~- like δῐωκω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~ξομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~ξεσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ξομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ξῃ", "%ε~ξεσθον", "%ε~ξεσθε";
    future_perfect_ind_pass_3: "%ε~ξεται", "%ε~ξεσθον", "%ε~ξονται";
    future_perfect_opt_pass_1: "%ε~ξοιμην", _, "%ε~ξοιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~ξοιο", "%ε~ξοισθον", "%ε~ξοισθε";
    future_perfect_opt_pass_3: "%ε~ξοιτο", "%ε~ξοισθην", "%ε~ξοιντο";
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "%ε~ξεσθαι";
    participle_futp: _, _, "%ε~ξομενος";
    ),
    // Θερᾰπευω: 2 words (ἱκετευω, οἰκετευω). Like Βουλευω, except in 48 cells: future_ind_pass_3 du, perfect_ind_act_1 sg, perfect_ind_act_2 sg, perfect_ind_act_2 pl, perfect_ind_act_3 sg, perfect_ind_act_3 pl, ….
    conjugation!("θερᾰπευω", 2, "~ω", like Βουλευω;
    stem pass_: "~θησ- like θερᾰπευω";
    stem pass: "~θ- like ποιεω";
    future_ind_pass_3: _, derived, _;
    perfect_ind_act_1: "%ε~κᾰ", _, _;
    perfect_ind_act_2: "%ε~κᾰς", _, "%ε~κᾰτε";
    perfect_ind_act_3: "%ε~κε|%ε~κεν", _, "%ε~κᾱσῐ|%ε~κᾱσῐν";
    perfect_ind_mid_1: _, _, "%ε~μεθᾰ";
    perfect_ind_mid_2: _, _, "%ε~σθε";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, _, derived;
    perfect_subj_act_1: "%ε~κω", _, "%ε~κωμεν";
    perfect_subj_act_2: "%ε~κῃς", "%ε~κητον", "%ε~κητε";
    perfect_subj_act_3: "%ε~κῃ", derived, "%ε~κωσῐ|%ε~κωσῐν";
    perfect_subj_mid_1: "%ε~μένος ὦ", _, _;
    perfect_subj_mid_3: _, _, "%ε~μένοι ὦσῐ|%ε~μένοι ὦσῐν";
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: "%ε~κοιμῐ|%ε~κοιην", _, _;
    perfect_opt_act_2: "%ε~κοις|%ε~κοιης", _, _;
    perfect_opt_act_3: "%ε~κοι|%ε~κοιη", _, _;
    perfect_imperative_act_2: _, _, "%ε~κετε";
    perfect_imperative_act_3: "%ε~κετω", "%ε~κετων", _;
    perfect_imperative_mid_2: _, _, derived;
    perfect_imperative_mid_3: "%ε~σθω", "%ε~σθων", derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: "%ε~κεναι", _, _;
    participle_perf: "%ε~κως", "%ε~μενος", derived;
    ),
    // Ἐκφερω: 2 words (ἐκφερω, ὑπεκφευγω). Like Ἰαινω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐκφερω", 2, "~κ~ω", like Ἰαινω;
    stem lemma: "~κ~- like βᾰπτῐζω";
    stem imperfect: "~ξε~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    infinitive_aor: derived, _, _;
    participle_aor: derived, derived, _;
    ),
    // Ἐφᾰγον: 2 words (ἐφᾰγον, ἐπορον). Like Λλῡμῐ, except in 18 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, aorist_subj_act_1 sg, aorist_subj_act_2 sg, ….
    conjugation!("ἐφᾰγον", 2, "ἐ~ον", like Λλῡμῐ;
    stem aorist_ind_act_1_sg: "~- like ἐπορον";
    ind_act_1: "ἐ~ον", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: "~ῃς", "~ητον", _;
    aorist_subj_act_3: "~ῃ", _, _;
    aorist_opt_act_1: "~οιμῐ", _, "~οιμεν";
    aorist_opt_act_2: "~οις", _, _;
    aorist_opt_act_3: "~οι", _, "~οιεν";
    aorist_imperative_act_2: "~ε", _, "~ετε";
    aorist_imperative_act_3: _, _, "~οντων";
    infinitive_aor: "~ειν", _, _;
    participle_aor: "~ων", _, _;
    ),
    // Εἰδον: 2 words (εἰπον, εἰδον). Like Ἐφᾰγον, except in 6 cells: ind_act_1 sg, future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du.
    conjugation!("εἰδον", 2, "ε~ον", like Ἐφᾰγον;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like εἰδον";
    stem aorist_subj_act_1_sg: "~- like ἀπειπον";
    ind_act_1: "ε~ον", _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Πτᾰρνῠμαι: 2 words (πτᾰρνῠμαι, καινῠμαι). Like Ἐφᾰγον, except in 37 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("πτᾰρνῠμαι", 2, "~νῠμαι", like Ἐφᾰγον;
    ind_act_1: "~νῠμαι", _, _;
    ind_mid_1: "~νῠμαι", _, "~νῠμεθᾰ";
    ind_mid_2: "~νῠσαι", _, _;
    ind_mid_3: _, "~νῠσθον", _;
    ind_pass_2: _, "~νῠσθον", "~νῠσθε";
    ind_pass_3: "~νῠται", "~νῠσθον", "~νῠνται";
    subj_mid_1: "~νῠωμαι", _, "~νῠωμεθᾰ";
    subj_mid_2: "~νῠῃ", "~νῠησθον", _;
    subj_mid_3: "~νῠηται", _, "~νῠωνται";
    subj_pass_2: "~νῠῃ", _, "~νῠησθε";
    opt_mid_1: "~νῠοιμην", _, "~νῠοιμεθᾰ";
    opt_mid_2: "~νῠοιο", "~νῠοισθον", "~νῠοισθε";
    opt_mid_3: "~νῠοιτο", "~νῠοισθην", "~νῠοιντο";
    present_imperative_mid_2: "~νῠσο", "~νῠσθον", "~νῠσθε";
    present_imperative_mid_3: "~νῠσθω", _, "~νῠσθων";
    present_imperative_pass_2: _, "~νῠσθον", "~νῠσθε";
    present_imperative_pass_3: _, "~νῠσθων", "~νῠσθων";
    infinitive_pres: _, _, "~νῠσθαι";
    participle_pres: _, _, "~νῠμενος";
    ),
    // Ξυμπολεμεω: 2 words (συμπολεμεω, ξυμπολεμεω). Like Σταθμαω, except in 70 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ξυμπολεμεω", 2, "~υμ~εω", like Σταθμαω;
    stem lemma: "~ῠμ~- like ξυνναυμᾰχεω";
    stem imperfect: "~ῠνε~- like ξυνναυμᾰχεω";
    stem future_ind_act_1_sg: "~ῠμ~ησ- like ποιεω";
    stem pass_: "~ῠμ~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠνε~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῠνε~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ῠμ~ησ- like ποιεω";
    stem pass: "~ῠμ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠμ%ε~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῠμ%ε~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῠμ%ε~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_3: _, derived, _;
    subj_mid_1: _, _, derived;
    subj_mid_2: _, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    infinitive_pres: _, _, derived;
    infinitive_perf: _, _, derived;
    participle_pres: _, _, derived;
    ),
    // Κᾰτακειμαι: 2 words (κᾰτακειμαι, δῐακειμαι). Like Ἐκφερω, except in 72 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("κᾰτακειμαι", 2, "~α~ειμαι", like Ἐκφερω;
    stem imperfect: "~ε~ει- like δῐακειμαι";
    stem future_ind_act_1_sg: "~ᾰ~εισ- like ἑπομαι";
    ind_act_1: "~α~ειμαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: "~ᾰ~ειμαι", _, "~ᾰ~ειμεθα";
    ind_mid_2: "~ᾰ~εισαι", _, _;
    ind_mid_3: _, "~ᾰ~εισθον", _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ᾰ~ωμαι", _, "~ᾰ~ωμεθᾰ";
    subj_mid_2: "~ᾰ~εῃ", "~ᾰ~εησθον", _;
    subj_mid_3: "~ᾰ~εηται", _, "~ᾰ~εωνται";
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: "~ᾰ~οιμην", _, "~ᾰ~οιμεθᾰ";
    opt_mid_2: "~ᾰ~οιο", "~ᾰ~οισθον", "~ᾰ~οισθε";
    opt_mid_3: "~ᾰ~οιτο", "~ᾰ~οισθην", "~ᾰ~οιντο";
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: "~ᾰ~εισο", "~ᾰ~εισθον", "~ᾰ~εισθον";
    present_imperative_mid_3: "~ᾰ~εισθω", _, "~ᾰ~εισθων";
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Ξῠνοιδᾰ: 2 words (ξῠνοιδᾰ, προοιδᾰ). Like Τεθνηκοι with `δᾰ` after each pattern, except in 54 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, subj_act_1 sg, ….
    conjugation!("ξῠνοιδᾰ", 2, "~οιδᾰ", like Τεθνηκοι with "δᾰ";
    ind_act_1: _, _, "~ϊσμεν";
    ind_act_2: "~οισθᾰ|~οιδᾰς", "~ϊστον", _;
    ind_act_3: "~οιδε", _, "~ϊσᾱσῐ";
    subj_act_1: "~ειδω", _, "~ειδωμεν";
    subj_act_2: "~ειδῃς", "~ειδητον", _;
    subj_act_3: "~ειδῃ", _, "~ειδωσῐ|~ειδωσῐν";
    opt_act_1: "~ειδειην", _, "~ειδειμεν|~ειδειημεν";
    opt_act_2: "~ειδειης", "~ειδειτον", "~ειδειτε|~ειδειητε";
    opt_act_3: "~ειδειη", "~ειδειτην", "~ειδειεν|~ειδειησᾰν";
    present_imperative_act_2: "~ϊσθῐ", _, "~ϊστε";
    present_imperative_act_3: _, _, "~ϊστων";
    imperfect_act_1: "~ῃδη|~ῃδειν", _, "~ῃσμεν|~ῃδεμεν|~ῃδειμεν";
    imperfect_act_2: "~ῃδησθᾰ|~ῃδεις", "~ῃστον", "~ῃστε|~ῃδειτε|~ῃδετε";
    imperfect_act_3: "~ῃδει|~ῃδειν", _, "~ῃσᾰν|~ῃδεσᾰν";
    future_ind_mid_1: "~εισομαι", _, _;
    future_ind_mid_2: "~εισῃ|~εισει", "~εισεσθον", _;
    future_ind_mid_3: "~εισεται", _, _;
    future_opt_mid_1: "~εισοιμην", _, _;
    future_opt_mid_3: "~εισοιτο", _, _;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_subj_act_3: _, derived, derived;
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    infinitive_pres: "~ειδεναι", _, _;
    participle_pres: "~ειδως", _, _;
    ),
    // Συγκειμαι: 2 words (συγκειμαι, ξυγκειμαι). Like Κᾰτακειμαι, except in 26 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_mid_3 pl, ….
    conjugation!("συγκειμαι", 2, "~γ~ειμαι", like Κᾰτακειμαι;
    stem imperfect: "~νε~ε- like συγκειμαι";
    stem future_ind_act_1_sg: "~γ~εισ- like εἰσερχομαι";
    ind_act_1: "~γ~ειμαι", _, _;
    ind_mid_1: "~γ~ειμαι", _, "~γ~ειμεθα";
    ind_mid_2: "~γ~εισαι", _, _;
    ind_mid_3: _, "~γ~εισθον", "~γ~εινται|~γ~εᾰται|~γ~εονται|~γ~ειᾰται";
    subj_mid_1: "~γ~ωμαι", _, "~γ~ωμεθᾰ";
    subj_mid_2: "~γ~εῃ", "~γ~εησθον", _;
    subj_mid_3: "~γ~εηται|~γ~ειται", _, "~γ~εωνται|~γ~ειωνται";
    opt_mid_1: "~γ~οιμην", _, "~γ~οιμεθᾰ";
    opt_mid_2: "~γ~οιο", "~γ~οισθον", "~γ~οισθε";
    opt_mid_3: "~γ~οιτο", "~γ~οισθην", "~γ~οιντο";
    present_imperative_mid_2: "~γ~εισο", "~γ~εισθον", "~γ~εισθον";
    present_imperative_mid_3: "~γ~εισθω", _, "~γ~εισθων";
    future_ind_mid_3: _, derived, _;
    ),
    // Κορινθιαζομαι: 2 words (κορινθιαζομαι, νισσομαι). Like Κᾰτακειμαι, except in 49 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("κορινθιαζομαι", 2, "~ι~ομαι", like Κᾰτακειμαι;
    ind_act_1: "~ι~ομαι", _, _;
    ind_mid_1: "~ῐ~ομαι", _, "~ῐ~ομεθᾰ";
    ind_mid_2: "~ῐ~ῃ", _, _;
    ind_mid_3: _, "~ῐ~εσθον", _;
    ind_pass_2: _, "~ῐ~εσθον", "~ῐ~εσθε";
    ind_pass_3: "~ῐ~εται", "~ῐ~εσθον", "~ῐ~ονται";
    subj_mid_1: "~ῐ~ωμαι", _, "~ῐ~ωμεθᾰ";
    subj_mid_2: "~ῐ~ῃ", "~ῐ~ησθον", _;
    subj_mid_3: "~ῐ~ηται", _, "~ῐ~ωνται";
    subj_pass_2: "~ῐ~ῃ", _, "~ῐ~ησθε";
    opt_mid_1: "~ῐ~οιμην", _, "~ῐ~οιμεθᾰ";
    opt_mid_2: "~ῐ~οιο", "~ῐ~οισθον", "~ῐ~οισθε";
    opt_mid_3: "~ῐ~οιτο", "~ῐ~οισθην", "~ῐ~οιντο";
    present_imperative_mid_2: "~ῐ~ου", "~ῐ~εσθον", "~ῐ~εσθε";
    present_imperative_mid_3: "~ῐ~εσθω", _, "~ῐ~εσθων";
    present_imperative_pass_2: _, "~ῐ~εσθον", "~ῐ~εσθε";
    present_imperative_pass_3: _, "~ῐ~εσθων", "~ῐ~εσθων";
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, derived, _;
    imperfect_mid_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    infinitive_pres: _, _, "~ῐ~εσθαι";
    participle_pres: _, _, "~ῐ~ομενος";
    ),
    // Στεφανοω: 2 words (στεφανοω, κᾰτασκηνοω). Like Νεκραγωγεω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("στεφανοω", 2, "~α~οω", like Νεκραγωγεω;
    stem lemma: "~ᾰ~- like γῡροω";
    stem imperfect: "~ᾰ~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ᾰ~ωσ- like ἀπαιτεω";
    stem pass_: "~ᾰ~ωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ωσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ωθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ωσ- like ποιεω";
    stem pass: "~ᾰ~ωθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ωκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ω- like σβεννῡμῐ";
    stem perfect_ind_mid_2_sg: "~ᾰ~ω- like σκοπεω";
    stem pluperfect: "~ᾰ~ω- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἐ~ᾰ~ωκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Συνεπομαι: 2 words (συνεπομαι, ξυνεπομαι). Like Μᾰρνᾰμαι, except in 45 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("συνεπομαι", 2, "~υνεπομαι", like Μᾰρνᾰμαι;
    stem imperfect: "~ῠνειπ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ῠνεψ- like εἰσερχομαι";
    stem aorist_ind_act_1_sg: "~ῠνεσπ- like ὑπογῐγνομαι";
    stem aorist_subj_act_1_sg: "~ῠσπ- like ὑπογῐγνομαι";
    ind_act_1: "~υνεπομαι", _, _;
    ind_mid_1: "~ῠνεπομαι", _, "~ῠνεπομεθᾰ";
    ind_mid_2: "~ῠνεπῃ|~ῠνεπει", _, _;
    ind_mid_3: _, "~ῠνεπεσθον", _;
    ind_pass_2: _, "~ῠνεπεσθον", "~ῠνεπεσθε";
    ind_pass_3: "~ῠνεπεται", "~ῠνεπεσθον", "~ῠνεπονται";
    subj_mid_1: "~ῠνεπωμαι", _, "~ῠνεπωμεθᾰ";
    subj_mid_2: "~ῠνεπῃ", "~ῠνεπησθον", _;
    subj_mid_3: "~ῠνεπηται", _, "~ῠνεπωνται";
    subj_pass_2: "~ῠνεπῃ", _, "~ῠνεπησθε";
    opt_mid_1: "~ῠνεποιμην", _, "~ῠνεποιμεθᾰ";
    opt_mid_2: "~ῠνεποιο", "~ῠνεποισθον", "~ῠνεποισθε";
    opt_mid_3: "~ῠνεποιτο", "~ῠνεποισθην", "~ῠνεποιντο";
    present_imperative_mid_2: "~ῠνεπου", "~ῠνεπεσθον", "~ῠνεπεσθε";
    present_imperative_mid_3: "~ῠνεπεσθω", _, "~ῠνεπεσθων";
    present_imperative_pass_2: _, "~ῠνεπεσθον", "~ῠνεπεσθε";
    present_imperative_pass_3: _, "~ῠνεπεσθων", "~ῠνεπεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: _, _, "~ῠνεπεσθαι";
    participle_pres: _, _, "~ῠνεπομενος";
    ),
    // Λαλαγεω: 2 words (καναχεω, λαλαγεω). Like Ἐκκᾰλεω, except in 77 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λαλαγεω", 2, "~α~α~εω", like Ἐκκᾰλεω;
    stem lemma: "~ᾰ~ᾰ~- like ποιεω";
    stem imperfect: "~ᾰ~ᾰ~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ᾰ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ᾰ~ηθ- like ἐχω";
    stem pass: "~ᾰ~ᾰ~ηθ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: _, _, derived;
    perfect_ind_act_2: _, derived, _;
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
    perfect_opt_act_1: derived, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_opt_mid_1: derived, _, derived;
    perfect_opt_mid_2: derived, derived, derived;
    perfect_opt_mid_3: derived, derived, derived;
    perfect_imperative_act_2: derived, derived, _;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Ξυνναυμᾰχεω: 2 words (συνναυμᾰχεω, ξυνναυμᾰχεω). Like Λαλαγεω, except in 77 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ξυνναυμᾰχεω", 2, "~υ~~εω", like Λαλαγεω;
    stem lemma: "~ῠ~~- like ξυνναυμᾰχεω";
    stem imperfect: "~ῠ~ε~- like ξυνναυμᾰχεω";
    stem future_ind_act_1_sg: "~ῠ~~ησ- like ξυνναυμᾰχεω";
    stem aorist_ind_act_1_sg: "~ῠ~ε~ησ- like ξυνναυμᾰχεω";
    stem aorist_subj_act_1_sg: "~ῠ~~ησ- like ξυνναυμᾰχεω";
    ind_act_3: _, derived, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_3: _, derived, _;
    subj_mid_1: _, _, derived;
    subj_mid_2: _, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_1: derived, _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_subj_pass_1: derived, _, _;
    aorist_subj_pass_3: _, derived, derived;
    aorist_opt_mid_1: derived, _, _;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    infinitive_pres: _, _, derived;
    participle_pres: _, _, derived;
    participle_aor: _, derived, _;
    ),
    // Μετᾰκᾰλεω: 2 words (μηχᾰνορρᾰφεω, μετᾰκᾰλεω). Like Ἐκκᾰλεω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("μετᾰκᾰλεω", 2, "~ᾰ~ᾰ~εω", like Ἐκκᾰλεω;
    stem lemma: "~α~α~- like ποιεω";
    stem imperfect: "~ε~α~- like εὐλογεω";
    stem future_ind_act_1_sg: "~α~α~εσ- like ἐχω";
    stem pass_: "~α~α~εθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~α~εσ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ε~α~εθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~α~α~εσ- like ἐχω";
    stem pass: "~α~α~εθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~α~εκα~εκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~α~εκα~ε- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~α~εκα~ε- like εὐλογεω";
    stem pluperfect: "~ε~εκα~ε- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Επῐλῡω: 2 words (επῐβουλευω, επῐλῡω). Like Πεμπω, except in 74 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("επῐλῡω", 2, "ε~ῐ~ω", like Πεμπω;
    stem lemma: "~ῐ~- like επῐλῡω";
    stem imperfect: "~ε~- like επῐλῡω";
    stem future_ind_act_1_sg: "~ῐ~σ- like ερεω";
    stem aorist_ind_act_1_sg: "~ε~σ- like επῐλῡω";
    stem aorist_subj_act_1_sg: "~ῐ~σ- like επῐλῡω";
    stem perfect_ind_act_1_sg: "~ῐ%ε~κ- like επῐλῡω";
    stem perfect_ind_mid_1_sg: "~ῐ%ε~- like επῐλῡω";
    stem perfect_ind_mid_2_sg: "~ῐ%ε~- like επῐλῡω";
    stem pluperfect: "~ε%ε~- like επῐλῡω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἑ~ῐ~θησομαι", _, _;
    future_ind_pass_3: _, "ἑ~ῐ~θησεσθον", _;
    aorist_ind_pass_1: "ἑ~ε~θην", _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: "ἑ~ῐ~θω", _, _;
    aorist_subj_pass_3: _, "ἑ~ῐ~θητον", _;
    aorist_imperative_pass_2: "ἑ~ῐ~θητῐ", "ἑ~ῐ~θητον", "ἑ~ῐ~θητε";
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_act_1: "ἑ~ε%ε~κειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ερεω: 2 words (ερεω, ετεω). Like Λλῡμῐ, except in 26 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ερεω", 2, "ε~εω", like Λλῡμῐ;
    stem lemma: "~- like ερεω";
    stem future_ind_act_1_sg: "~ησ- like ερεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
    // Στερεω: 1 word (στερεω). Like Σκοπεω, except in 40 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_act_3 du, aorist_subj_act_3 pl, aorist_subj_mid_2 sg, ….
    conjugation!("στερεω", 1, "~εω", like Σκοπεω;
    stem future_ind_act_1_sg: "~- like λογῐζομαι";
    stem pass_: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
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
    perfect_ind_act_3: derived, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_3: _, _, "ἐ~ημένοι ὦσῐ";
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
    // Ἀθῡρω: 1 word (ἀγρευω). Like Ἐγγῐζω, except in 163 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀθῡρω", 1, "ἀ~ω", like Ἐγγῐζω;
    stem imperfect: "~- like ἐλπῐζω";
    stem future_ind_act_1_sg: "~σ- like ἀθῡρω";
    stem aorist_ind_act_1_sg: "~σ- like ἐρωτᾰω";
    stem aorist_ind_pass_1_sg: "~θην- like ἐρωτᾰω";
    stem perfect_ind_act_1_sg: "~κ- like ἐρωτᾰω";
    stem perfect_ind_mid_2_sg: "~- like ἐρωτᾰω";
    stem pluperfect: "~- like ἐρωτᾰω";
    ind_act_1: "ἀ~ω", _, "ἀ~ομεν";
    ind_act_2: "ἀ~εις", "ἀ~ετον", _;
    ind_act_3: "ἀ~ει", _, "ἀ~ουσῐ|ἀ~ουσῐν";
    ind_mid_1: "ἀ~ομαι", _, "ἀ~ομεθᾰ";
    ind_mid_2: "ἀ~ῃ|ἀ~ει", _, _;
    ind_mid_3: _, "ἀ~εσθον", _;
    ind_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    ind_pass_3: "ἀ~εται", "ἀ~εσθον", "ἀ~ονται";
    subj_act_1: "ἀ~ω", _, "ἀ~ωμεν";
    subj_act_2: "ἀ~ῃς", _, _;
    subj_act_3: "ἀ~ῃ", "ἀ~ητον", "ἀ~ωσῐ|ἀ~ωσῐν";
    subj_mid_1: _, _, "ἀ~ωμεθᾰ";
    subj_mid_2: _, "ἀ~ησθον", _;
    subj_mid_3: "ἀ~ηται", _, "ἀ~ωνται";
    subj_pass_1: "ἀ~ωμαι", _, _;
    subj_pass_2: _, _, "ἀ~ησθε";
    opt_act_1: "ἀ~οιμῐ", _, "ἀ~οιμεν";
    opt_act_2: "ἀ~οις", "ἀ~οιτον", "ἀ~οιτε";
    opt_act_3: "ἀ~οι", "ἀ~οιτην", "ἀ~οιεν";
    opt_mid_1: "ἀ~οιμην", _, "ἀ~οιμεθᾰ";
    opt_mid_2: "ἀ~οιο", "ἀ~οισθον", "ἀ~οισθε";
    opt_mid_3: "ἀ~οιτο", "ἀ~οισθην", "ἀ~οιντο";
    present_imperative_act_2: "ἀ~ε", _, "ἀ~ετε";
    present_imperative_act_3: _, _, "ἀ~οντων";
    present_imperative_mid_2: "ἀ~ου", "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_mid_3: _, _, "ἀ~εσθων";
    present_imperative_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_pass_3: "ἀ~εσθω", "ἀ~εσθων", "ἀ~εσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἀ~θησομαι", _, _;
    future_ind_pass_2: derived, _, _;
    future_ind_pass_3: _, "ἀ~θησεσθον", _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_1: "ἀ~σω", _, _;
    aorist_subj_act_2: "ἀ~σῃς", "ἀ~σητον", _;
    aorist_subj_act_3: "ἀ~σῃ", _, derived;
    aorist_subj_mid_1: _, _, "ἀ~σωμεθᾰ";
    aorist_subj_mid_2: _, "ἀ~σησθον", _;
    aorist_subj_pass_1: "ἀ~θω", _, _;
    aorist_subj_pass_3: _, "ἀ~θητον", derived;
    aorist_opt_act_1: "ἀ~σαιμῐ", _, "ἀ~σαιμεν";
    aorist_opt_act_2: "ἀ~σειᾰς", _, _;
    aorist_opt_act_3: "ἀ~σειε", _, "ἀ~σειᾰν";
    aorist_opt_mid_1: "ἀ~σαιμην", _, _;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    aorist_imperative_act_2: "ἀ~σον", _, "ἀ~σᾰτε";
    aorist_imperative_act_3: _, _, "ἀ~σᾰντων";
    aorist_imperative_mid_2: "ἀ~σαι", "ἀ~σᾰσθον", _;
    aorist_imperative_mid_3: _, _, "ἀ~σᾰσθων";
    aorist_imperative_pass_2: "ἀ~θητῐ", "ἀ~θητον", "ἀ~θητε";
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_1: "ἠ~μαι", _, _;
    perfect_ind_mid_3: "ἠ~ται", derived, _;
    perfect_ind_pass_1: _, _, "ἠ~μεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_act_3: _, _, derived;
    perfect_subj_mid_1: _, _, "ἠ~μένοι ὦμεν";
    perfect_subj_mid_2: "ἠ~μένος ᾖς", "ἠ~μένω ἦτον", "ἠ~μένοι ἦτε";
    perfect_subj_mid_3: "ἠ~μένος ᾖ", _, "ἠ~μένοι ὦσῐ";
    perfect_subj_pass_1: "ἠ~μένος ὦ", _, _;
    perfect_opt_mid_1: "ἠ~μένος εἴην", _, "ἠ~μένοι εἴημεν";
    perfect_opt_mid_2: "ἠ~μένος εἴης", "ἠ~μένω εἴητον", "ἠ~μένοι εἴητε";
    perfect_opt_mid_3: "ἠ~μένος εἴη", "ἠ~μένω εἰήτην", "ἠ~μένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_act_1: "ἠ~κειν", _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "ἠ~σομαι", _, _;
    future_perfect_ind_mid_3: _, "ἠ~σεσθον", _;
    future_perfect_ind_pass_1: _, _, "ἠ~σομεθᾰ";
    future_perfect_ind_pass_2: "ἠ~σῃ", "ἠ~σεσθον", "ἠ~σεσθε";
    future_perfect_ind_pass_3: "ἠ~σεται", "ἠ~σεσθον", "ἠ~σονται";
    future_perfect_opt_pass_1: "ἠ~σοιμην", _, "ἠ~σοιμεθᾰ";
    future_perfect_opt_pass_2: "ἠ~σοιο", "ἠ~σοισθον", "ἠ~σοισθε";
    future_perfect_opt_pass_3: "ἠ~σοιτο", "ἠ~σοισθην", "ἠ~σοιντο";
    infinitive_pres: "ἀ~ειν", _, "ἀ~εσθαι";
    infinitive_aor: "ἀ~σαι", _, _;
    infinitive_perf: _, _, derived;
    infinitive_futp: _, _, "ἠ~σεσθαι";
    participle_pres: "ἀ~ων", _, "ἀ~ομενος";
    participle_aor: "ἀ~σᾱς", "ἀ~σᾰμενος", _;
    participle_perf: _, _, "ἠ~μενος";
    participle_futp: _, _, "ἠ~σομενος";
    ),
    // Ὀμνῠω: 1 word (ὀρῠττω). Like Πῠρσαινω, except in 73 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ὀμνῠω", 1, "ὀ~ω", like Πῠρσαινω;
    ind_act_1: "ὀ~ω", _, "ὀ~ομεν";
    ind_act_2: "ὀ~εις", "ὀ~ετον", _;
    ind_act_3: "ὀ~ει", _, "ὀ~ουσῐ|ὀ~ουσῐν";
    ind_mid_1: "ὀ~ομαι", _, "ὀ~ομεθᾰ";
    ind_mid_2: "ὀ~ῃ|ὀ~ει", _, _;
    ind_mid_3: _, "ὀ~εσθον", _;
    ind_pass_2: _, "ὀ~εσθον", "ὀ~εσθε";
    ind_pass_3: "ὀ~εται", "ὀ~εσθον", "ὀ~ονται";
    subj_act_1: "ὀ~ω", _, "ὀ~ωμεν";
    subj_act_2: "ὀ~ῃς", _, _;
    subj_act_3: "ὀ~ῃ", "ὀ~ητον", "ὀ~ωσῐ|ὀ~ωσῐν";
    subj_mid_1: _, _, "ὀ~ωμεθᾰ";
    subj_mid_2: _, "ὀ~ησθον", _;
    subj_mid_3: "ὀ~ηται", _, "ὀ~ωνται";
    subj_pass_1: "ὀ~ωμαι", _, _;
    subj_pass_2: _, _, "ὀ~ησθε";
    opt_act_1: "ὀ~οιμῐ", _, "ὀ~οιμεν";
    opt_act_2: "ὀ~οις", "ὀ~οιτον", "ὀ~οιτε";
    opt_act_3: "ὀ~οι", "ὀ~οιτην", "ὀ~οιεν";
    opt_mid_1: "ὀ~οιμην", _, "ὀ~οιμεθᾰ";
    opt_mid_2: "ὀ~οιο", "ὀ~οισθον", "ὀ~οισθε";
    opt_mid_3: "ὀ~οιτο", "ὀ~οισθην", "ὀ~οιντο";
    present_imperative_act_2: "ὀ~ε", _, "ὀ~ετε";
    present_imperative_act_3: _, _, "ὀ~οντων";
    present_imperative_mid_2: "ὀ~ου", "ὀ~εσθον", "ὀ~εσθε";
    present_imperative_mid_3: _, _, "ὀ~εσθων";
    present_imperative_pass_2: _, "ὀ~εσθον", "ὀ~εσθε";
    present_imperative_pass_3: "ὀ~εσθω", "ὀ~εσθων", "ὀ~εσθων";
    imperfect_act_1: "ὠ~ον", _, _;
    imperfect_act_2: "ὠ~ες", "ὠ~ετον", "ὠ~ετε";
    imperfect_act_3: "ὠ~ε|ὠ~εν", _, "ὠ~ον";
    imperfect_mid_1: "ὠ~ομην", _, "ὠ~ομεθᾰ";
    imperfect_mid_2: "ὠ~ου", _, _;
    imperfect_mid_3: "ὠ~ετο", _, "ὠ~οντο";
    imperfect_pass_2: _, "ὠ~εσθον", "ὠ~εσθε";
    imperfect_pass_3: _, "ὠ~εσθην", _;
    infinitive_pres: "ὀ~ειν", _, "ὀ~εσθαι";
    participle_pres: "ὀ~ων", _, "ὀ~ομενος";
    ),
    // Αἰσθᾰνομαι: 1 word (αἰσθᾰνομαι). Like Βουλομαι, except in 138 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("αἰσθᾰνομαι", 1, "αἰ~ᾰνομαι", like Βουλομαι;
    stem pass: "~ηθ- like αἰσθᾰνομαι";
    ind_act_1: "αἰ~ᾰνομαι", _, _;
    ind_mid_1: "αἰ~ανομαι", _, "αἰ~ανομεθᾰ";
    ind_mid_2: "αἰ~ανῃ|αἰ~ανει", _, _;
    ind_mid_3: _, "αἰ~ανεσθον", _;
    ind_pass_2: _, "αἰ~ανεσθον", "αἰ~ανεσθε";
    ind_pass_3: "αἰ~ανεται", "αἰ~ανεσθον", "αἰ~ανονται";
    subj_mid_1: "αἰ~ανωμαι", _, "αἰ~ανωμεθᾰ";
    subj_mid_2: "αἰ~ανῃ", "αἰ~ανησθον", _;
    subj_mid_3: "αἰ~ανηται", _, "αἰ~ανωνται";
    subj_pass_2: "αἰ~ανῃ", _, "αἰ~ανησθε";
    opt_mid_1: "αἰ~ανοιμην", _, "αἰ~ανοιμεθᾰ";
    opt_mid_2: "αἰ~ανοιο", "αἰ~ανοισθον", "αἰ~ανοισθε";
    opt_mid_3: "αἰ~ανοιτο", "αἰ~ανοισθην", "αἰ~ανοιντο";
    present_imperative_mid_2: "αἰ~ανου", "αἰ~ανεσθον", "αἰ~ανεσθε";
    present_imperative_mid_3: "αἰ~ανεσθω", _, "αἰ~ανεσθων";
    present_imperative_pass_2: _, "αἰ~ανεσθον", "αἰ~ανεσθε";
    present_imperative_pass_3: _, "αἰ~ανεσθων", "αἰ~ανεσθων";
    imperfect_mid_1: "ᾐ~ανομην", _, "ᾐ~ανομεθᾰ";
    imperfect_mid_2: "ᾐ~ανου", "ᾐ~ανεσθον", _;
    imperfect_mid_3: "ᾐ~ανετο", _, "ᾐ~ανοντο";
    imperfect_pass_2: _, _, "ᾐ~ανεσθε";
    imperfect_pass_3: _, "ᾐ~ανεσθην", _;
    future_ind_mid_1: "αἰ~ησομαι", _, _;
    future_ind_mid_2: "αἰ~ησῃ|αἰ~ησει", "αἰ~ησεσθον", _;
    future_ind_mid_3: "αἰ~ησεται", _, _;
    future_ind_pass_1: "αἰ~ηθησομαι|αἰ~ανθησομαι", _, "αἰ~ηθησομεθᾰ|αἰ~ανθησομεθᾰ";
    future_ind_pass_2: "αἰ~ηθησῃ|αἰ~ηθησει|αἰ~ανθησῃ|αἰ~ανθησει", "αἰ~ηθησεσθον|αἰ~ανθησεσθον", "αἰ~ηθησεσθε|αἰ~ανθησεσθε";
    future_ind_pass_3: "αἰ~ηθησεται|αἰ~ανθησεται", _, "αἰ~ηθησονται|αἰ~ανθησονται";
    future_opt_mid_1: "αἰ~ησοιμην", _, _;
    future_opt_mid_3: "αἰ~ησοιτο", _, _;
    future_opt_pass_1: "αἰ~ηθησοιμην|αἰ~ανθησοιμην", _, "αἰ~ηθησοιμεθᾰ|αἰ~ανθησοιμεθᾰ";
    future_opt_pass_2: "αἰ~ηθησοιο|αἰ~ανθησοιο", "αἰ~ηθησοισθον|αἰ~ανθησοισθον", "αἰ~ηθησοισθε|αἰ~ανθησοισθε";
    future_opt_pass_3: "αἰ~ηθησοιτο|αἰ~ανθησοιτο", "αἰ~ηθησοισθην|αἰ~ανθησοισθην", "αἰ~ηθησοιντο|αἰ~ανθησοιντο";
    aorist_ind_mid_1: "ᾐ~ομην|ᾐ~ησᾰμην", _, "ᾐ~ομεθᾰ|ᾐ~ησᾰμεθᾰ";
    aorist_ind_mid_2: "ᾐ~ου|ᾐ~ησω", "ᾐ~εσθον|ᾐ~ησᾰσθον", "ᾐ~εσθε|ᾐ~ησᾰσθε";
    aorist_ind_mid_3: "ᾐ~ετο|ᾐ~ησᾰτο", "ᾐ~εσθην|ᾐ~ησᾰσθην", "ᾐ~οντο|ᾐ~ησᾰντο";
    aorist_ind_pass_1: "ᾐ~ηθην", _, _;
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
    pluperfect_mid_1: "ᾐ~ημην", _, _;
    pluperfect_mid_2: "ᾐ~ησο", "ᾐ~ησθον", _;
    pluperfect_mid_3: "ᾐ~ητο", _, "ᾐ~ηντο";
    pluperfect_pass_1: _, _, "ᾐ~ημεθᾰ";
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
    // Τρυπαω: 1 word (τρυπαω). Like Ἐκφερω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τρυπαω", 1, "~υ~αω", like Ἐκφερω;
    stem lemma: "~ῡ~- like φοιτᾰω";
    stem imperfect: "~ῡ~- like φοιτᾰω";
    stem aorist_ind_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῡ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῡ~η- like χρημᾰτῐζω";
    stem perfect_ind_mid_2_sg: "~ῡ~η- like ποιεω";
    stem pluperfect_act: "~ῡ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~ῡ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Μειδᾰω: 1 word (μειδᾰω). Like Λλῡμῐ, except in 4 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du, aorist_subj_act_3 du.
    conjugation!("μειδᾰω", 1, "~ᾰω", like Λλῡμῐ;
    stem lemma: "~ι- like μειδᾰω";
    stem imperfect: "~ι- like μειδᾰω";
    stem aorist_ind_act_1_sg: "~ιᾱσ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ιᾱσ- like ξυνναυμᾰχεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Ἀνᾰχρονῐζομαι: 1 word (ἀνᾰχρονῐζομαι). Like Ἐπευχομαι, except in 77 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἀνᾰχρονῐζομαι", 1, "~ᾰ~ζομαι", like Ἐπευχομαι;
    stem imperfect: "~ε~ζ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~α~- like ὑποκοριζομαι";
    stem pass_: "~α~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~σ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ε~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~α~σ- like ἑπομαι";
    stem pass: "~α~σθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α%ε~σ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~α%ε~- like σῠνᾰρπᾰζω";
    stem pluperfect: "~ε%ε~- like σῠνᾰρπᾰζω";
    ind_act_1: "~ᾰ~ζομαι", _, _;
    ind_mid_1: "~α~ζομαι", _, "~α~ζομεθᾰ";
    ind_mid_2: "~α~ζῃ|~α~ζει", _, _;
    ind_mid_3: _, "~α~ζεσθον", _;
    ind_pass_2: _, "~α~ζεσθον", "~α~ζεσθε";
    ind_pass_3: "~α~ζεται", "~α~ζεσθον", "~α~ζονται";
    subj_mid_1: "~α~ζωμαι", _, "~α~ζωμεθᾰ";
    subj_mid_2: "~α~ζῃ", "~α~ζησθον", _;
    subj_mid_3: "~α~ζηται", _, "~α~ζωνται";
    subj_pass_2: "~α~ζῃ", _, "~α~ζησθε";
    opt_mid_1: "~α~ζοιμην", _, "~α~ζοιμεθᾰ";
    opt_mid_2: "~α~ζοιο", "~α~ζοισθον", "~α~ζοισθε";
    opt_mid_3: "~α~ζοιτο", "~α~ζοισθην", "~α~ζοιντο";
    present_imperative_mid_2: "~α~ζου", "~α~ζεσθον", "~α~ζεσθε";
    present_imperative_mid_3: "~α~ζεσθω", _, "~α~ζεσθων";
    present_imperative_pass_2: _, "~α~ζεσθον", "~α~ζεσθε";
    present_imperative_pass_3: _, "~α~ζεσθων", "~α~ζεσθων";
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~α~ζεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~α~ζομενος";
    ),
    // Σῠμμᾰχομαι: 1 word (σῠμμᾰχομαι). Like Κορινθιαζομαι, except in 39 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("σῠμμᾰχομαι", 1, "~ῠμ~ομαι", like Κορινθιαζομαι;
    stem future_ind_act_1_sg: "~υμ~- like ὑποκοριζομαι";
    stem aorist_ind_act_1_sg: "~υνε~εσ- like μηκᾰομαι";
    stem aorist_subj_act_1_sg: "~υμ~εσ- like ἑπομαι";
    ind_act_1: "~ῠμ~ομαι", _, _;
    ind_mid_1: "~υμ~ομαι", _, "~υμ~ομεθᾰ";
    ind_mid_2: "~υμ~ῃ|~υμ~ει", _, _;
    ind_mid_3: _, "~υμ~εσθον", _;
    ind_pass_2: _, "~υμ~εσθον", "~υμ~εσθε";
    ind_pass_3: "~υμ~εται", "~υμ~εσθον", "~υμ~ονται";
    subj_mid_1: "~υμ~ωμαι", _, "~υμ~ωμεθᾰ";
    subj_mid_2: "~υμ~ῃ", "~υμ~ησθον", _;
    subj_mid_3: "~υμ~ηται", _, "~υμ~ωνται";
    subj_pass_2: "~υμ~ῃ", _, "~υμ~ησθε";
    opt_mid_1: "~υμ~οιμην", _, "~υμ~οιμεθᾰ";
    opt_mid_2: "~υμ~οιο", "~υμ~οισθον", "~υμ~οισθε";
    opt_mid_3: "~υμ~οιτο", "~υμ~οισθην", "~υμ~οιντο";
    present_imperative_mid_2: "~υμ~ου", "~υμ~εσθον", "~υμ~εσθε";
    present_imperative_mid_3: "~υμ~εσθω", _, "~υμ~εσθων";
    present_imperative_pass_2: _, "~υμ~εσθον", "~υμ~εσθε";
    present_imperative_pass_3: _, "~υμ~εσθων", "~υμ~εσθων";
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: _, _, "~υμ~εσθαι";
    participle_pres: _, _, "~υμ~ομενος";
    ),
    // Κᾰθημαι: 1 word (κᾰθημαι). Like Κᾰτακειμαι, except in 44 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_mid_1 sg, ….
    conjugation!("κᾰθημαι", 1, "~ᾰ~μαι", like Κᾰτακειμαι;
    stem pluperfect: "~α~- like κᾰθημαι";
    ind_act_1: "~ᾰ~μαι", _, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    subj_mid_1: derived, _, derived;
    subj_mid_2: derived, derived, _;
    subj_mid_3: derived, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, derived, _;
    imperfect_mid_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    pluperfect_pass_1: derived, _, derived;
    pluperfect_pass_2: derived, derived, derived;
    pluperfect_pass_3: derived, derived, derived;
    ),
    // Ἐπῐκᾰλεω: 1 word (ἐπῐκᾰλεω). Like Μετᾰκᾰλεω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπῐκᾰλεω", 1, "~ῐ~ᾰ~εω", like Μετᾰκᾰλεω;
    stem lemma: "~ι~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ι~α~- like χρημᾰτῐζω";
    stem pass_: "~ι%ε~~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~α~εσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ε~~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ι~α~εσ- like ποιεω";
    stem pass: "~ι~~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ι%ε~~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ι%ε~~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ι%ε~~η- like εὐλογεω";
    stem pluperfect_act: "~ε%ε~~ηκ- like εὐλογεω";
    stem pluperfect: "~ε%ε~~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Χρη: 1 word (χρη). Like Λλῡμῐ, except in 13 cells: ind_act_1 sg, ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, imperfect_act_1 sg, ….
    conjugation!("χρη", 1, "~η", like Λλῡμῐ;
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
    // Ἠλθον: 1 word (ἠλθον). Like Ἐφᾰγον, except in 22 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 sg, aorist_ind_act_2 du, aorist_ind_act_3 sg, ….
    conjugation!("ἠλθον", 1, "ἠ~ον", like Ἐφᾰγον;
    ind_act_1: "ἠ~ον", _, _;
    aorist_ind_act_1: "ἠ~ον", _, "ἠ~ομεν";
    aorist_ind_act_2: "ἠ~ες", "ἠ~ετον", _;
    aorist_ind_act_3: "ἠ~ε|ἠ~εν", _, "ἠ~ον";
    aorist_subj_act_1: "ἐ~ω", _, _;
    aorist_subj_act_2: "ἐ~ῃς", "ἐ~ητον", _;
    aorist_subj_act_3: "ἐ~ῃ", _, "ἐ~ωσῐ|ἐ~ωσῐν";
    aorist_opt_act_1: "ἐ~οιμῐ", _, "ἐ~οιμεν";
    aorist_opt_act_2: "ἐ~οις", _, _;
    aorist_opt_act_3: "ἐ~οι", _, "ἐ~οιεν";
    aorist_imperative_act_2: "ἐ~ε", _, "ἐ~ετε";
    aorist_imperative_act_3: _, _, "ἐ~οντων";
    infinitive_aor: "ἐ~ειν", _, _;
    participle_aor: "ἐ~ων", _, _;
    ),
    // Ἀρνυμαι: 1 word (ἀρνυμαι). Like Πτᾰρνῠμαι, except in 22 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 sg, aorist_ind_act_2 du, aorist_ind_act_3 sg, ….
    conjugation!("ἀρνυμαι", 1, "~νυμαι", like Πτᾰρνῠμαι;
    stem aorist_ind_act_1_sg: "~- like ὑπογῐγνομαι";
    stem aorist_subj_act_1_sg: "~- like ὑπογῐγνομαι";
    ind_act_1: "~νυμαι", _, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Ἐπεφνον: 1 word (ἐπεφνον). Like Ἐφᾰγον, except in 32 cells: ind_act_1 sg, aorist_subj_act_3 du, perfect_ind_mid_2 sg, perfect_ind_mid_2 du, perfect_ind_mid_3 pl, perfect_ind_pass_1 sg, ….
    conjugation!("ἐπεφνον", 1, "ἐ~νον", like Ἐφᾰγον;
    stem pass_: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ν- like ἐπεφνον";
    stem aorist_subj_act_1_sg: "~ν- like εἰσερχομαι";
    stem perfect_ind_mid_1_sg: "~α- like εὐλογεω";
    ind_act_1: "ἐ~νον", _, _;
    aorist_subj_act_3: _, derived, _;
    perfect_ind_mid_2: "~ασαι", "~ασθον", _;
    perfect_ind_mid_3: _, _, "~ανται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: _, _, "~ασθε";
    perfect_ind_pass_3: derived, _, _;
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
    // Μετεκῑᾰθον: 1 word (μετεκῑᾰθον). Like Κᾰθημαι, except in 10 cells: ind_act_1 sg, aorist_subj_act_3 du, pluperfect_mid_1 sg, pluperfect_mid_1 pl, pluperfect_mid_2 sg, pluperfect_mid_2 du, ….
    conjugation!("μετεκῑᾰθον", 1, "~ε~ον", like Κᾰθημαι;
    stem aorist_ind_act_1_sg: "~ε~- like εἰσερχομαι";
    stem aorist_subj_act_1_sg: "~α~- like εἰσερχομαι";
    ind_act_1: "~ε~ον", _, _;
    aorist_subj_act_3: _, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Πεπνῡμαι: 1 word (πεπνῡμαι). Like Λλῡμῐ, except in 4 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("πεπνῡμαι", 1, "πε~μαι", like Λλῡμῐ;
    stem aorist_ind_pass_1_sg: "~θην- like ποιεω";
    stem pass: "~θ- like ποιεω";
    ind_act_1: "πε~μαι", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Περνημῐ: 1 word (περνημῐ). Like Λλῡμῐ, except in 6 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_3 du, future_ind_mid_3 du.
    conjugation!("περνημῐ", 1, "~νημῐ", like Λλῡμῐ;
    stem future_ind_act_1_sg: "~- like περνημῐ";
    stem pass_: "~ᾰθησ- like ποιεω";
    ind_act_1: "~νημῐ", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
    // Ἐπῐστᾰμαι: 1 word (ἐπῐστᾰμαι). Like Κᾰτακειμαι, except in 36 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_mid_1 sg, ….
    conjugation!("ἐπῐστᾰμαι", 1, "ἐ~ῐ~ᾰμαι", like Κᾰτακειμαι;
    stem aorist_ind_pass_1_sg: "~ι~ηθην- like ἐρωτᾰω";
    stem pass: "~ι~ηθ- like ἐλπῐζω";
    ind_act_1: "ἐ~ῐ~ᾰμαι", _, _;
    ind_mid_1: "ἐ~ι~ᾰμαι", _, "ἐ~ι~ᾰμεθᾰ";
    ind_mid_2: "ἐ~ι~ᾰσαι|ἐ~ι~ᾳ|ἐ~ι~ῃ", _, _;
    ind_mid_3: _, "ἐ~ι~ᾰσθον", _;
    subj_mid_1: "ἐ~ι~ωμαι|ἐ~ι~ωμαι", _, "ἐ~ι~ωμεθᾰ";
    subj_mid_2: "ἐ~ι~ῃ", "ἐ~ι~ησθον", _;
    subj_mid_3: "ἐ~ι~ηται", _, "ἐ~ι~ωνται";
    opt_mid_1: "ἐ~ι~αιμην", _, "ἐ~ι~αιμεθᾰ";
    opt_mid_2: "ἐ~ι~αιο", "ἐ~ι~αισθον", "ἐ~ι~αισθε";
    opt_mid_3: "ἐ~ι~αιτο", "ἐ~ι~αισθην", "ἐ~ι~αιντο";
    present_imperative_mid_2: "ἐ~ι~ᾰσο|ἐ~ι~ω", "ἐ~ι~ᾰσθον", "ἐ~ι~ᾰσθε";
    present_imperative_mid_3: "ἐ~ι~ᾰσθω", _, "ἐ~ι~ᾰσθων";
    imperfect_mid_1: "ἠ~ι~ᾰμην", _, "ἠ~ι~ᾰμεθᾰ";
    imperfect_mid_2: "ἠ~ῐ~ω|ἠ~ῐ~ᾰσο", "ἠ~ι~ᾰσθον", _;
    imperfect_mid_3: "ἠ~ι~ᾰτο", _, "ἠ~ι~ᾰντο";
    future_ind_mid_1: "ἐ~ι~ησομαι", _, _;
    future_ind_mid_2: "ἐ~ι~ησῃ|ἐ~ι~ησει", "ἐ~ι~ησεσθον", _;
    future_ind_mid_3: "ἐ~ι~ησεται", _, _;
    future_opt_mid_1: "ἐ~ι~ησοιμην", _, _;
    future_opt_mid_3: "ἐ~ι~ησοιτο", _, _;
    ),
    // Ἀπαυραω: 1 word (ἀπαυραω). Like Μετεκῑᾰθον, except in 11 cells: ind_act_1 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("ἀπαυραω", 1, "~α~αω", like Μετεκῑᾰθον;
    stem imperfect: "~η~- like ἀπαυραω";
    stem future_ind_act_1_sg: "~ο~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ο~- like εὐλογεω";
    stem aorist_subj_act_1_sg: "~ο~- like ποιεω";
    ind_act_1: "~α~αω", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Προκειμαι: 1 word (προκειμαι). Like Κᾰτακειμαι, except in 38 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_mid_1 sg, ….
    conjugation!("προκειμαι", 1, "~~ειμαι", like Κᾰτακειμαι;
    ind_act_1: "~~ειμαι", _, _;
    ind_mid_1: "~~ειμαι", _, "~~ειμεθα";
    ind_mid_2: "~~εισαι", _, _;
    ind_mid_3: _, "~~εισθον", _;
    subj_mid_1: "~~ωμαι", _, "~~ωμεθᾰ";
    subj_mid_2: "~~εῃ", "~~εησθον", _;
    subj_mid_3: "~~εηται", _, "~~εωνται|~~ειωνται";
    opt_mid_1: "~~οιμην", _, "~~οιμεθᾰ";
    opt_mid_2: "~~οιο", "~~οισθον", "~~οισθε";
    opt_mid_3: "~~οιτο", "~~οισθην", "~~οιντο";
    present_imperative_mid_2: "~~εισο", "~~εισθον", "~~εισθον";
    present_imperative_mid_3: "~~εισθω", _, "~~εισθων";
    imperfect_mid_1: "~ε~ειμην|~υ~ειμην", _, "~ε~ειμεθα|~υ~ειμεθα";
    imperfect_mid_2: "~ε~εισο|~υ~εισο", "~ε~εισθον|~υ~εισθον", "~ε~εισθε|~υ~εισθε";
    imperfect_mid_3: "~ε~ειτο|~υ~ειτο", "~ε~εισθην|~υ~εισθην", "~ε~εατο|~υ~εατο";
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_mid_3: derived, _, _;
    future_opt_mid_1: derived, _, _;
    future_opt_mid_3: derived, _, _;
    ),
    // Ἐπῐπειθομαι: 1 word (ἐπῐπειθομαι). Like Κᾰτακειμαι, except in 25 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_mid_1 sg, ….
    conjugation!("ἐπῐπειθομαι", 1, "~ῐ~θομαι", like Κᾰτακειμαι;
    stem imperfect: "~ε~θ- like ὑποκοριζομαι";
    stem future_ind_act_1_sg: "~ι~σ- like εἰσερχομαι";
    ind_act_1: "~ῐ~θομαι", _, _;
    ind_mid_1: "~ι~θομαι", _, "~ι~θομεθᾰ";
    ind_mid_2: "~ι~θῃ|~ι~θει", _, _;
    ind_mid_3: _, "~ι~θεσθον", _;
    subj_mid_1: "~ι~θωμαι", _, "~ι~θωμεθᾰ";
    subj_mid_2: "~ι~θῃ", "~ι~θησθον", _;
    subj_mid_3: "~ι~θηται", _, "~ι~θωνται";
    opt_mid_1: "~ι~θοιμην", _, "~ι~θοιμεθᾰ";
    opt_mid_2: "~ι~θοιο", "~ι~θοισθον", "~ι~θοισθε";
    opt_mid_3: "~ι~θοιτο", "~ι~θοισθην", "~ι~θοιντο";
    present_imperative_mid_2: "~ι~θου", "~ι~θεσθον", "~ι~θεσθε";
    present_imperative_mid_3: "~ι~θεσθω", _, "~ι~θεσθων";
    future_ind_mid_3: _, derived, _;
    ),
    // Ἐπισευω: 1 word (ἐπισευω). Like Κᾰθημαι, except in 37 cells: ind_act_1 sg, perfect_ind_mid_1 sg, perfect_ind_mid_3 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 sg, ….
    conjugation!("ἐπισευω", 1, "~ι~ευω", like Κᾰθημαι;
    stem perfect_ind_mid_2_sg: "~ι~ῠ- like εὐλογεω";
    stem pluperfect: "~ε~ῠ- like εὐλογεω";
    ind_act_1: "~ι~ευω", _, _;
    perfect_ind_mid_1: "~ι~ῠμαι", _, _;
    perfect_ind_mid_3: "~ι~ῠται", derived, _;
    perfect_ind_pass_1: _, _, "~ι~ῠμεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: "~ι~ύμενος ὦ", _, "~ι~ύμενοι ὦμεν";
    perfect_subj_mid_2: "~ι~ύμενος ᾖς", "~ι~ύμενω ἦτον", "~ι~ύμενοι ἦτε";
    perfect_subj_mid_3: "~ι~ύμενος ᾖ", _, "~ι~ύμενοι ὦσῐ|~ι~ύμενοι ὦσῐν";
    perfect_opt_mid_1: "~ι~ύμενος εἴην", _, "~ι~ύμενοι εἴημεν";
    perfect_opt_mid_2: "~ι~ύμενος εἴης", "~ι~ύμενω εἴητον", "~ι~ύμενοι εἴητε";
    perfect_opt_mid_3: "~ι~ύμενος εἴη", "~ι~ύμενω εἰήτην", "~ι~ύμενοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_mid_1: _, _, derived;
    pluperfect_mid_2: _, _, derived;
    pluperfect_mid_3: _, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, "~ι~υμενος", _;
    ),
    // Δειμᾰτοω: 1 word (δειμᾰτοω). Like Ζωγρᾰφεω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δειμᾰτοω", 1, "~ᾰ~οω", like Ζωγρᾰφεω;
    stem lemma: "~α~- like γῡροω";
    stem imperfect: "~α~ου- like γῡροω";
    stem future_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass_: "~α~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ωθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass: "~α~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~α~ωκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~ω- like χρημᾰτῐζω";
    stem perfect_ind_mid_2_sg: "~α~ω- like ποιεω";
    stem pluperfect_act: "~α~ωκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κορυσσω: 1 word (κορυσσω). Like Ἐφᾰγον, except in 28 cells: ind_act_1 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("κορυσσω", 1, "~υσσω", like Ἐφᾰγον;
    stem imperfect: "~ῠσσ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~ῠσσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσσ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ῠ- like κορυσσω";
    ind_act_1: "~υσσω", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_pass_1: "%ε~υθμαι", _, "%ε~υθμεθᾰ";
    perfect_ind_pass_3: "%ε~ῠσται", _, _;
    perfect_subj_pass_1: "%ε~υθμένος ὦ", _, "%ε~υθμένοι ὦμεν";
    perfect_subj_pass_2: "%ε~υθμένος ᾖς", "%ε~υθμένω ἦτον", "%ε~υθμένοι ἦτε";
    perfect_subj_pass_3: "%ε~υθμένος ᾖ", "%ε~υθμένω ἦτον", "%ε~υθμένοι ὦσῐ|%ε~υθμένοι ὦσῐν";
    perfect_opt_pass_1: "%ε~υθμένος εἴην", _, "%ε~υθμένοι εἴημεν";
    perfect_opt_pass_2: "%ε~υθμένος εἴης", "%ε~υθμένω εἴητον", "%ε~υθμένοι εἴητε";
    perfect_opt_pass_3: "%ε~υθμένος εἴη", "%ε~υθμένω εἰήτην", "%ε~υθμένοι εἴησᾰν";
    ),
    // Κεκᾰδον: 1 word (κεκᾰδον). Like Μετεκῑᾰθον, except in 9 cells: ind_act_1 sg, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 du, future_ind_act_3 sg, future_ind_act_3 pl, ….
    conjugation!("κεκᾰδον", 1, "~ᾰ~ον", like Μετεκῑᾰθον;
    stem aorist_ind_act_1_sg: "~ᾰ~- like ἀνᾰλᾰμβᾰνω";
    stem aorist_subj_act_1_sg: "~ᾰ~- like ἀνᾰγω";
    ind_act_1: "~ᾰ~ον", _, _;
    future_ind_act_1: "~α~ησω", _, "~α~ησομεν";
    future_ind_act_2: _, "~α~ησετον", _;
    future_ind_act_3: "~α~ησει", _, "~α~ησουσῐ|~α~ησουσῐν";
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Κᾰτᾰκλαω: 1 word (κᾰτᾰκλαω). Like Ξυνναυμᾰχεω, except in 71 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("κᾰτᾰκλαω", 1, "~ᾰ~ᾰ~αω", like Ξυνναυμᾰχεω;
    stem lemma: "~ᾰ~α~- like φοιτᾰω";
    stem imperfect: "~α~ε~- like ἀπαυραω";
    stem aorist_ind_act_1_sg: "~ᾰ~ε~ᾰσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~α~ε~ασθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~α~ᾰσ- like ποιεω";
    stem pass: "~ᾰ~α~ασθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ᾰ%ε~ᾰσ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ᾰ~ᾰ%ε~ᾰσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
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
    infinitive_fut: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Ἀγωνιζομαι: 1 word (ἀγωνιζομαι). Like Λλῡμῐ, except in 65 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ….
    conjugation!("ἀγωνιζομαι", 1, "ἀ~ιζομαι", like Λλῡμῐ;
    stem future_ind_act_1_sg: "~ῐ- like ᾰντᾰποκρῑνομαι";
    stem aorist_subj_act_1_sg: "~ῐσ- like ᾰντᾰποκρῑνομαι";
    ind_act_1: "ἀ~ιζομαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "ἀ~ῐζομαι", _, "ἀ~ῐζομεθᾰ";
    ind_mid_2: "ἀ~ῐζῃ|ἀ~ῐζει", _, _;
    ind_mid_3: _, "ἀ~ῐζεσθον", _;
    subj_mid_1: "ἀ~ῐζωμαι", _, "ἀ~ῐζωμεθᾰ";
    subj_mid_2: "ἀ~ῐζῃ", "ἀ~ῐζησθον", _;
    subj_mid_3: "ἀ~ῐζηται", _, "ἀ~ῐζωνται";
    opt_mid_1: "ἀ~ῐζοιμην", _, "ἀ~ῐζοιμεθᾰ";
    opt_mid_2: "ἀ~ῐζοιο", "ἀ~ῐζοισθον", "ἀ~ῐζοισθε";
    opt_mid_3: "ἀ~ῐζοιτο", "ἀ~ῐζοισθην", "ἀ~ῐζοιντο";
    present_imperative_mid_2: "ἀ~ῐζου", "ἀ~ῐζεσθον", "ἀ~ῐζεσθε";
    present_imperative_mid_3: "ἀ~ῐζεσθω", _, "ἀ~ῐζεσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: "ἠ~ῐζομην", _, "ἠ~ῐζομεθᾰ";
    imperfect_mid_2: "ἠ~ῐζου", "ἠ~ῐζεσθον", _;
    imperfect_mid_3: "ἠ~ῐζετο", _, "ἠ~ῐζοντο";
    future_ind_mid_3: _, derived, _;
    aorist_ind_mid_1: "ἠ~ῐσᾰμην", _, _;
    aorist_ind_mid_2: "ἠ~ῐσω", "ἠ~ῐσᾰσθον", _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἠ~ῐσμαι", _, _;
    perfect_ind_mid_2: "ἠ~ῐσαι", "ἠ~ῐσθον", _;
    perfect_ind_mid_3: "ἠ~ῐσται", _, "ἠ~ῐδᾰται";
    perfect_subj_mid_1: _, _, "ἠ~ῐσμένοι ὦμεν";
    perfect_subj_mid_2: "ἠ~ῐσμένος ᾖς", "ἠ~ῐσμένω ἦτον", "ἠ~ῐσμένοι ἦτε";
    perfect_subj_mid_3: "ἠ~ῐσμένος ᾖ", _, "ἠ~ῐσμένοι ὦσῐ|ἠ~ῐσμένοι ὦσῐν";
    perfect_opt_mid_1: "ἠ~ῐσμένος εἴην", _, "ἠ~ῐσμένοι εἴημεν";
    perfect_opt_mid_2: "ἠ~ῐσμένος εἴης", "ἠ~ῐσμένω εἴητον", "ἠ~ῐσμένοι εἴητε";
    perfect_opt_mid_3: "ἠ~ῐσμένος εἴη", "ἠ~ῐσμένω εἰήτην", "ἠ~ῐσμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἠ~ῐσο", _, "ἠ~ῐσθε";
    perfect_imperative_mid_3: _, _, "ἠ~ῐσθων";
    pluperfect_mid_1: "ἠ~ῐσμην", _, _;
    pluperfect_mid_2: "ἠ~ῐσο", "ἠ~ῐσθον", _;
    pluperfect_mid_3: "ἠ~ῐστο", _, "ἠ~ῐδᾰτο";
    ),
    // Ἀπιστεω: 1 word (ἀπιστεω). Like Ἐκφερω, except in 32 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀπιστεω", 1, "ἀ~ι~εω", like Ἐκφερω;
    stem lemma: "~ῐ~- like ᾰνθρωπεω";
    stem imperfect: "~ῐ~- like ᾰνθρωπεω";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ᾰνθρωπεω";
    stem pass_: "~ῐ~ηθησ- like ᾰντᾰποκρῑνομαι";
    stem aorist_ind_act_1_sg: "~ῐ~ησ- like ἐλπῐζω";
    stem aorist_subj_act_1_sg: "~ῐ~ησ- like ᾰνθρωπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    stem aorist_subj_act_1_sg: "~ῐσ- like ξυνναυμᾰχεω";
    ind_act_1: "~ιζω", _, _;
    future_ind_act_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Διαφορεω: 1 word (διαφορεω). Like Πεμπω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("διαφορεω", 1, "~ια~εω", like Πεμπω;
    stem lemma: "~ῐᾰ~- like ποιεω";
    stem imperfect: "~ῐε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ῐᾰ~ησ- like ποιεω";
    stem pass_: "~ῐᾰ~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῐε~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῐε~ηθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ῐᾰ~ησ- like ποιεω";
    stem pass: "~ῐᾰ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῐᾰ%ε~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῐᾰ%ε~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῐᾰ%ε~η- like εὐλογεω";
    stem pluperfect_act: "~ῐε%ε~ηκ- like εὐλογεω";
    stem pluperfect: "~ῐε%ε~η- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Τελεθω: 1 word (τελεθω). Like Λλῡμῐ, except in 5 cells: ind_act_3 du, subj_mid_3 du, present_imperative_act_2 du, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("τελεθω", 1, "~ω", like Λλῡμῐ;
    stem lemma: "~εσκ- like τελεθω";
    ind_act_3: _, derived, _;
    subj_mid_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Δῐᾰσευομαι: 1 word (δῐᾰσευομαι). Like Κορινθιαζομαι, except in 46 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("δῐᾰσευομαι", 1, "~ᾰσ~υομαι", like Κορινθιαζομαι;
    stem imperfect: "~~σευ- like εἰσερχομαι";
    stem perfect_ind_mid_1_sg: "~~σσῠ- like ὑποκοριζομαι";
    stem perfect_ind_mid_2_sg: "~~σσῠ- like δῐᾰσευομαι";
    ind_act_1: "~ᾰσ~υομαι", _, _;
    ind_mid_1: "~ασ~υομαι", _, "~ασ~υομεθᾰ";
    ind_mid_2: "~ασ~υῃ|~ασ~υει", _, _;
    ind_mid_3: _, "~ασ~υεσθον", _;
    ind_pass_2: _, "~ασ~υεσθον", "~ασ~υεσθε";
    ind_pass_3: "~ασ~υεται", "~ασ~υεσθον", "~ασ~υονται";
    subj_mid_1: "~ασ~υωμαι", _, "~ασ~υωμεθᾰ";
    subj_mid_2: "~ασ~υῃ", "~ασ~υησθον", _;
    subj_mid_3: "~ασ~υηται", _, "~ασ~υωνται";
    subj_pass_2: "~ασ~υῃ", _, "~ασ~υησθε";
    opt_mid_1: "~ασ~υοιμην", _, "~ασ~υοιμεθᾰ";
    opt_mid_2: "~ασ~υοιο", "~ασ~υοισθον", "~ασ~υοισθε";
    opt_mid_3: "~ασ~υοιτο", "~ασ~υοισθην", "~ασ~υοιντο";
    present_imperative_mid_2: "~ασ~υου", "~ασ~υεσθον", "~ασ~υεσθε";
    present_imperative_mid_3: "~ασ~υεσθω", _, "~ασ~υεσθων";
    present_imperative_pass_2: _, "~ασ~υεσθον", "~ασ~υεσθε";
    present_imperative_pass_3: _, "~ασ~υεσθων", "~ασ~υεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: _, derived, _;
    infinitive_pres: _, _, "~ασ~υεσθαι";
    participle_pres: _, _, "~ασ~υομενος";
    ),
    // Φθιω: 1 word (φθιω). Like Πῠρσαινω, except in 106 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φθιω", 1, "~ιω", like Πῠρσαινω;
    stem lemma: "~ῐν- like βουλευω";
    stem imperfect: "~ῐν- like βουλευω";
    stem aorist_ind_act_1_sg: "~- like φθιω";
    stem aorist_ind_pass_1_sg: "~ῐθην- like ποιεω";
    stem pass: "~ῐθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῐνηκ- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    perfect_ind_act_3: _, derived, _;
    infinitive_fut: "~ῑσειν|~εισειν|~ῐνησειν", "~ῑσεσθαι|~εισεσθαι|~ῐνησεσθαι", _;
    infinitive_aor: "~ῑσαι|~εισαι|~ῐνησαι", "~ῑσᾰσθαι|~εισᾰσθαι|~ῐνησᾰσθαι", _;
    participle_fut: "~ῑσων|~εισων|~ῐνησων", "~ῑσομενος|~εισομενος|~ῐνησομενος", _;
    participle_aor: "~ῑσᾱς|~εισᾱς|~ῐνησᾱς", "~ῑσᾰμενος|~εισᾰμενος|~ῐνησᾰμενος", _;
    ),
    // Οικειοομαι: 1 word (οικειοομαι). Like Μᾰρνᾰμαι, except in 45 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("οικειοομαι", 1, "οι~οομαι", like Μᾰρνᾰμαι;
    ind_act_1: "οι~οομαι", _, _;
    ind_mid_1: "οἰ~ουμαι", _, "οἰ~ουμεθᾰ";
    ind_mid_2: "οἰ~οι", _, _;
    ind_mid_3: _, "οἰ~ουσθον", _;
    ind_pass_2: _, "οἰ~ουσθον", "οἰ~ουσθε";
    ind_pass_3: "οἰ~ουται", "οἰ~ουσθον", "οἰ~ουνται";
    subj_mid_1: "οἰ~ωμαι", _, "οἰ~ωμεθᾰ";
    subj_mid_2: "οἰ~οι", "οἰ~ωσθον", _;
    subj_mid_3: "οἰ~ωται", _, "οἰ~ωνται";
    subj_pass_2: "οἰ~οι", _, "οἰ~ωσθε";
    opt_mid_1: "οἰ~οιμην", _, "οἰ~οιμεθᾰ";
    opt_mid_2: "οἰ~οιο", "οἰ~οισθον", "οἰ~οισθε";
    opt_mid_3: "οἰ~οιτο", "οἰ~οισθην", "οἰ~οιντο";
    present_imperative_mid_2: "οἰ~ου", "οἰ~ουσθον", "οἰ~ουσθε";
    present_imperative_mid_3: "οἰ~ουσθω", _, "οἰ~ουσθων";
    present_imperative_pass_2: _, "οἰ~ουσθον", "οἰ~ουσθε";
    present_imperative_pass_3: _, "οἰ~ουσθων", "οἰ~ουσθων";
    imperfect_mid_1: "ᾠ~ουμην", _, "ᾠ~ουμεθᾰ";
    imperfect_mid_2: "ᾠ~ου", "ᾠ~ουσθον", _;
    imperfect_mid_3: "ᾠ~ουτο", _, "ᾠ~ουντο";
    imperfect_pass_2: _, _, "ᾠ~ουσθε";
    imperfect_pass_3: _, "ᾠ~ουσθην", _;
    infinitive_pres: _, _, "οἰ~ουσθαι";
    participle_pres: _, _, "οἰ~ουμενος";
    ),
    // Συγκᾰκουργεω: 1 word (συγκᾰκουργεω). Like Ξυμπολεμεω, except in 67 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("συγκᾰκουργεω", 1, "~υγ~εω", like Ξυμπολεμεω;
    stem lemma: "~ῠγ~- like ποιεω";
    stem imperfect: "~ῠνε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass_: "~ῠγ~ηθησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass: "~ῠγ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠγ%ε~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ῠγ%ε~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῠγ%ε~η- like εὐλογεω";
    stem pluperfect_act: "~ῠγ%ε~ηκ- like σκοπεω";
    stem pluperfect: "~ῠγ%ε~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀποστατεω: 1 word (ἀποστατεω). Like Ξυνναυμᾰχεω, except in 36 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 du, ….
    conjugation!("ἀποστατεω", 1, "ἀ~ο~α~εω", like Ξυνναυμᾰχεω;
    stem lemma: "~ο~ᾰ~- like ἀποστατεω";
    stem imperfect: "~ε~ᾰ~- like ἀποστατεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: _, derived, _;
    future_ind_act_3: derived, _, derived;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, _;
    future_opt_act_3: derived, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: derived, derived, _;
    aorist_subj_act_3: derived, _, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Γεγονοι: 1 word (γεγονοι). Like Κᾰθημαι, except in 37 cells: ind_act_1 sg, perfect_ind_act_3 du, perfect_ind_mid_3 du, perfect_ind_pass_1 sg, perfect_ind_pass_2 sg, perfect_ind_pass_2 du, ….
    conjugation!("γεγονοι", 1, "~ο~οι", like Κᾰθημαι;
    stem perfect_ind_act_1_sg: "~ο~- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ε~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ε~η- like εὐλογεω";
    ind_act_1: "~ο~οι", _, _;
    perfect_ind_act_3: _, derived, _;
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
    // Γεγενησο: 1 word (γεγενησο). Like Λλῡμῐ, except in 32 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, perfect_ind_act_3 du, perfect_ind_mid_3 du, ….
    conjugation!("γεγενησο", 1, "~ενησο", like Λλῡμῐ;
    stem perfect_ind_act_1_sg: "~ον- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ενη- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ενη- like εὐλογεω";
    ind_act_1: "~ενησο", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    perfect_ind_act_3: _, derived, _;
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
    // Γεγενησθων: 1 word (γεγενησθων). Like Γεγενησθω with `` after each pattern (`ν` after ω), except in 1 cell: perfect_imperative_pass_3 sg.
    conjugation!("γεγενησθων", 1, "~ε~ησθων", like Γεγενησθω with "", "ν" after "ω";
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
    // Τεθνηκας: 1 word (τεθνηκας). Like Λλῡμῐ, except in 5 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, perfect_ind_act_3 du.
    conjugation!("τεθνηκας", 1, "~ας", like Λλῡμῐ;
    stem perfect_ind_act_1_sg: "~- like εὐλογεω";
    ind_act_1: "~ας", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    ),
    // Τεθνηκῃ: 1 word (τεθνηκῃ). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκῃ", 1, "~ῃ", like Τεθνηκας;
    ind_act_1: "~ῃ", _, _;
    ),
    // Τεθνηκοι: 1 word (τεθνηκοι). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκοι", 1, "~οι", like Τεθνηκας;
    ind_act_1: "~οι", _, _;
    ),
    // Τεθνηκοιη: 1 word (τεθνηκοιη). Like Τεθνηκοι with `` after each pattern (`η` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιη", 1, "~οιη", like Τεθνηκοι with "", "η" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοιμι: 1 word (τεθνηκοιμι). Like Τεθνηκοι with `` after each pattern (`μι` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιμι", 1, "~οιμι", like Τεθνηκοι with "", "μι" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοιην: 1 word (τεθνηκοιην). Like Τεθνηκοι with `` after each pattern (`ην` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιην", 1, "~οιην", like Τεθνηκοι with "", "ην" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοις: 1 word (τεθνηκοις). Like Τεθνηκοι with `` after each pattern (`ς` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοις", 1, "~οις", like Τεθνηκοι with "", "ς" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοιης: 1 word (τεθνηκοιης). Like Τεθνηκοι with `` after each pattern (`ης` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιης", 1, "~οιης", like Τεθνηκοι with "", "ης" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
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
    // Τεθνηκωμεν: 1 word (τεθνηκωμεν). Like Θωᾰω with `μεν` after each pattern, except in 91 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωμεν", 1, "~ωμεν", like Θωᾰω with "μεν";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: _, _, derived;
    subj_mid_2: derived, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: _, _, "~ᾰμεν";
    perfect_ind_act_2: _, "~ᾰτον", _;
    perfect_ind_act_3: "~ε|~εν", _, "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", _;
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκοιμεν: 1 word (τεθνηκοιμεν). Like Τεθνηκοι with `` after each pattern (`μεν` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιμεν", 1, "~οιμεν", like Τεθνηκοι with "", "μεν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκατε: 1 word (τεθνηκατε). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκατε", 1, "~ατε", like Τεθνηκας;
    ind_act_1: "~ατε", _, _;
    ),
    // Τεθνηκητε: 1 word (τεθνηκητε). Like Χρη with `τε` after each pattern, except in 27 cells: ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, future_ind_act_3 sg, future_ind_mid_3 sg, ….
    conjugation!("τεθνηκητε", 1, "~ητε", like Χρη with "τε";
    ind_act_3: derived, _, _;
    subj_act_3: derived, _, _;
    opt_act_3: derived, _, _;
    present_imperative_act_3: derived, _, _;
    future_ind_act_3: derived, _, _;
    future_ind_mid_3: derived, _, _;
    future_opt_act_3: derived, _, _;
    future_opt_mid_3: derived, _, _;
    perfect_ind_act_1: _, _, "~ᾰμεν";
    perfect_ind_act_2: _, "~ᾰτον", _;
    perfect_ind_act_3: "~ε|~εν", _, "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", _;
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    ),
    // Τεθνηκοιτε: 1 word (τεθνηκοιτε). Like Τεθνηκοι with `` after each pattern (`τε` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιτε", 1, "~οιτε", like Τεθνηκοι with "", "τε" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκετε: 1 word (τεθνηκετε). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκετε", 1, "~ετε", like Τεθνηκας;
    ind_act_1: "~ετε", _, _;
    ),
    // Τεθνηκασι: 1 word (τεθνηκασι). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκασι", 1, "~ασι", like Τεθνηκας;
    ind_act_1: "~ασι", _, _;
    ),
    // Τεθνηκασιν: 1 word (τεθνηκασιν). Like Τεθνηκασι with `` after each pattern (`ν` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκασιν", 1, "~ασιν", like Τεθνηκασι with "", "ν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκωσι: 1 word (τεθνηκωσι). Like Θωᾰω with `σι` after each pattern, except in 91 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωσι", 1, "~ωσι", like Θωᾰω with "σι";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: _, _, derived;
    subj_mid_2: derived, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: _, _, "~ᾰμεν";
    perfect_ind_act_2: _, "~ᾰτον", _;
    perfect_ind_act_3: "~ε|~εν", _, "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", _;
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκωσιν: 1 word (τεθνηκωσιν). Like Θωᾰω with `σιν` after each pattern, except in 91 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("τεθνηκωσιν", 1, "~ωσιν", like Θωᾰω with "σιν";
    ind_act_1: _, _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, _, _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: _, _, derived;
    subj_mid_2: derived, derived, _;
    subj_mid_3: derived, _, derived;
    subj_pass_1: derived, _, _;
    subj_pass_2: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, derived;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: derived, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: _, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    perfect_ind_act_1: _, _, "~ᾰμεν";
    perfect_ind_act_2: _, "~ᾰτον", _;
    perfect_ind_act_3: "~ε|~εν", _, "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", _;
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκοιεν: 1 word (τεθνηκοιεν). Like Τεθνηκοι with `` after each pattern (`εν` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιεν", 1, "~οιεν", like Τεθνηκοι with "", "εν" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοντων: 1 word (τεθνηκοντων). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκοντων", 1, "~οντων", like Τεθνηκας;
    ind_act_1: "~οντων", _, _;
    ),
    // Τεθνηκατον: 1 word (τεθνηκατον). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκατον", 1, "~ατον", like Τεθνηκας;
    ind_act_1: "~ατον", _, _;
    ),
    // Τεθνηκητον: 1 word (τεθνηκητον). Like Χρη with `τον` after each pattern, except in 27 cells: ind_act_3 sg, subj_act_3 sg, opt_act_3 sg, present_imperative_act_3 sg, future_ind_act_3 sg, future_ind_mid_3 sg, ….
    conjugation!("τεθνηκητον", 1, "~ητον", like Χρη with "τον";
    ind_act_3: derived, _, _;
    subj_act_3: derived, _, _;
    opt_act_3: derived, _, _;
    present_imperative_act_3: derived, _, _;
    future_ind_act_3: derived, _, _;
    future_ind_mid_3: derived, _, _;
    future_opt_act_3: derived, _, _;
    future_opt_mid_3: derived, _, _;
    perfect_ind_act_1: _, _, "~ᾰμεν";
    perfect_ind_act_2: _, "~ᾰτον", _;
    perfect_ind_act_3: "~ε|~εν", _, "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", "~ετον", _;
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    ),
    // Τεθνηκοιτον: 1 word (τεθνηκοιτον). Like Τεθνηκοι with `` after each pattern (`τον` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιτον", 1, "~οιτον", like Τεθνηκοι with "", "τον" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκοιτην: 1 word (τεθνηκοιτην). Like Τεθνηκοι with `` after each pattern (`την` after ι), except in 1 cell: perfect_opt_act_3 sg.
    conjugation!("τεθνηκοιτην", 1, "~οιτην", like Τεθνηκοι with "", "την" after "ι";
    perfect_opt_act_3: "~οι|~οιη", _, _;
    ),
    // Τεθνηκετον: 1 word (τεθνηκετον). Like Τεθνηκας, except in 1 cell: ind_act_1 sg.
    conjugation!("τεθνηκετον", 1, "~ετον", like Τεθνηκας;
    ind_act_1: "~ετον", _, _;
    ),
    // Τεθνηκετων: 1 word (τεθνηκετων). Like Τεθνηκετω with `` after each pattern (`ν` after ω).
    conjugation!("τεθνηκετων", 1, "~ετων", like Τεθνηκετω with "", "ν" after "ω";
    ),
    // Ἀντιπαρατασσομαι: 1 word (ἀντιπαρατασσομαι).
    conjugation!("ἀντιπαρατασσομαι", 1, "~ι~α~α~ασσομαι";
    stem imperfect: "~ῐ~ᾰ~ε~ᾰσσ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ῐ~ᾰ~ᾰ~ᾰξ- like εἰσερχομαι";
    stem pass_: "~ῐ~ᾰ~ᾰ~ᾰχθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῐ~ᾰ~ε~ᾰξ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ῐ~ᾰ~ε~ᾰχθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ῐ~ᾰ~ᾰ~ᾰξ- like ἑπομαι";
    stem pass: "~ῐ~ᾰ~ᾰ~ᾰχθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῐ~ᾰ~ᾰ~ετᾰ- like πᾰρᾰλλᾰσσω";
    stem perfect_ind_mid_2_sg: "~ῐ~ᾰ~ᾰ~ετᾰ- like ἀνᾰγω";
    stem pluperfect: "~ῐ~ᾰ~ε~ετᾰ- like ῥηγνῡμῐ";
    ind_act_1: "~ι~α~α~ασσομαι", _, _;
    ind_mid_1: "~ῐ~ᾰ~ᾰ~ᾰσσομαι", _, "~ῐ~ᾰ~ᾰ~ᾰσσομεθᾰ";
    ind_mid_2: "~ῐ~ᾰ~ᾰ~ᾰσσῃ|~ῐ~ᾰ~ᾰ~ᾰσσει", _, _;
    ind_mid_3: _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθον", _;
    ind_pass_2: _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθον", "~ῐ~ᾰ~ᾰ~ᾰσσεσθε";
    ind_pass_3: "~ῐ~ᾰ~ᾰ~ᾰσσεται", "~ῐ~ᾰ~ᾰ~ᾰσσεσθον", "~ῐ~ᾰ~ᾰ~ᾰσσονται";
    subj_mid_1: "~ῐ~ᾰ~ᾰ~ᾰσσωμαι", _, "~ῐ~ᾰ~ᾰ~ᾰσσωμεθᾰ";
    subj_mid_2: "~ῐ~ᾰ~ᾰ~ᾰσσῃ", "~ῐ~ᾰ~ᾰ~ᾰσσησθον", _;
    subj_mid_3: "~ῐ~ᾰ~ᾰ~ᾰσσηται", _, "~ῐ~ᾰ~ᾰ~ᾰσσωνται";
    subj_pass_2: "~ῐ~ᾰ~ᾰ~ᾰσσῃ", _, "~ῐ~ᾰ~ᾰ~ᾰσσησθε";
    opt_mid_1: "~ῐ~ᾰ~ᾰ~ᾰσσοιμην", _, "~ῐ~ᾰ~ᾰ~ᾰσσοιμεθᾰ";
    opt_mid_2: "~ῐ~ᾰ~ᾰ~ᾰσσοιο", "~ῐ~ᾰ~ᾰ~ᾰσσοισθον", "~ῐ~ᾰ~ᾰ~ᾰσσοισθε";
    opt_mid_3: "~ῐ~ᾰ~ᾰ~ᾰσσοιτο", "~ῐ~ᾰ~ᾰ~ᾰσσοισθην", "~ῐ~ᾰ~ᾰ~ᾰσσοιντο";
    present_imperative_mid_2: "~ῐ~ᾰ~ᾰ~ᾰσσου", "~ῐ~ᾰ~ᾰ~ᾰσσεσθον", "~ῐ~ᾰ~ᾰ~ᾰσσεσθε";
    present_imperative_mid_3: "~ῐ~ᾰ~ᾰ~ᾰσσεσθω", _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθων";
    present_imperative_pass_2: _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθον", "~ῐ~ᾰ~ᾰ~ᾰσσεσθε";
    present_imperative_pass_3: _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθων", "~ῐ~ᾰ~ᾰ~ᾰσσεσθων";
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~ῐ~ᾰ~ᾰ~ᾰσσεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ῐ~ᾰ~ᾰ~ᾰσσομενος";
    ),
    // Ἐπᾰνερχομαι: 1 word (ἐπᾰνερχομαι). Like Κορινθιαζομαι, except in 38 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἐπᾰνερχομαι", 1, "~ᾰ~ρχομαι", like Κορινθιαζομαι;
    stem aorist_ind_act_1_sg: "~α~λθ- like εἰσερχομαι";
    stem aorist_subj_act_1_sg: "~α~λθ- like εἰσερχομαι";
    ind_act_1: "~ᾰ~ρχομαι", _, _;
    ind_mid_1: "~α~ρχομαι", _, "~α~ρχομεθᾰ";
    ind_mid_2: "~α~ρχῃ|~α~ρχει", _, _;
    ind_mid_3: _, "~α~ρχεσθον", _;
    ind_pass_2: _, "~α~ρχεσθον", "~α~ρχεσθε";
    ind_pass_3: "~α~ρχεται", "~α~ρχεσθον", "~α~ρχονται";
    subj_mid_1: "~α~ρχωμαι", _, "~α~ρχωμεθᾰ";
    subj_mid_2: "~α~ρχῃ", "~α~ρχησθον", _;
    subj_mid_3: "~α~ρχηται", _, "~α~ρχωνται";
    subj_pass_2: "~α~ρχῃ", _, "~α~ρχησθε";
    opt_mid_1: "~α~ρχοιμην", _, "~α~ρχοιμεθᾰ";
    opt_mid_2: "~α~ρχοιο", "~α~ρχοισθον", "~α~ρχοισθε";
    opt_mid_3: "~α~ρχοιτο", "~α~ρχοισθην", "~α~ρχοιντο";
    present_imperative_mid_2: "~α~ρχου", "~α~ρχεσθον", "~α~ρχεσθε";
    present_imperative_mid_3: "~α~ρχεσθω", _, "~α~ρχεσθων";
    present_imperative_pass_2: _, "~α~ρχεσθον", "~α~ρχεσθε";
    present_imperative_pass_3: _, "~α~ρχεσθων", "~α~ρχεσθων";
    aorist_subj_act_3: _, derived, _;
    infinitive_pres: _, _, "~α~ρχεσθαι";
    participle_pres: _, _, "~α~ρχομενος";
    ),
    // Ἐπισκεπτομαι: 1 word (ἐπισκεπτομαι). Like Κᾰτακειμαι, except in 75 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἐπισκεπτομαι", 1, "~ι~πτομαι", like Κᾰτακειμαι;
    stem imperfect: "~ε~πτ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ῐ~ψ- like εἰσερχομαι";
    stem pass_: "~ῐ~πησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~ψ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ε~- like ἐπισκεπτομαι";
    stem aorist_subj_act_1_sg: "~ῐ~ψ- like ἑπομαι";
    stem pass: "~ῐ~- like ἐπισκεπτομαι";
    stem perfect_ind_mid_1_sg: "~ε~- like ἀνᾰπτω";
    stem perfect_ind_mid_2_sg: "~ε~- like ἀνᾰπτω";
    ind_act_1: "~ι~πτομαι", _, _;
    ind_mid_1: "~ῐ~πτομαι", _, "~ῐ~πτομεθᾰ";
    ind_mid_2: "~ῐ~πτῃ|~ῐ~πτει", _, _;
    ind_mid_3: _, "~ῐ~πτεσθον", _;
    ind_pass_2: _, "~ῐ~πτεσθον", "~ῐ~πτεσθε";
    ind_pass_3: "~ῐ~πτεται", "~ῐ~πτεσθον", "~ῐ~πτονται";
    subj_mid_1: "~ῐ~πτωμαι", _, "~ῐ~πτωμεθᾰ";
    subj_mid_2: "~ῐ~πτῃ", "~ῐ~πτησθον", _;
    subj_mid_3: "~ῐ~πτηται", _, "~ῐ~πτωνται";
    subj_pass_2: "~ῐ~πτῃ", _, "~ῐ~πτησθε";
    opt_mid_1: "~ῐ~πτοιμην", _, "~ῐ~πτοιμεθᾰ";
    opt_mid_2: "~ῐ~πτοιο", "~ῐ~πτοισθον", "~ῐ~πτοισθε";
    opt_mid_3: "~ῐ~πτοιτο", "~ῐ~πτοισθην", "~ῐ~πτοιντο";
    present_imperative_mid_2: "~ῐ~πτου", "~ῐ~πτεσθον", "~ῐ~πτεσθε";
    present_imperative_mid_3: "~ῐ~πτεσθω", _, "~ῐ~πτεσθων";
    present_imperative_pass_2: _, "~ῐ~πτεσθον", "~ῐ~πτεσθε";
    present_imperative_pass_3: _, "~ῐ~πτεσθων", "~ῐ~πτεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, derived, _;
    aorist_imperative_pass_2: _, derived, derived;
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
    infinitive_pres: _, _, "~ῐ~πτεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ῐ~πτομενος";
    ),
    // Κολυμβαω: 1 word (κολυμβαω). Like Μετεκῑᾰθον, except in 5 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du, future_ind_act_3 du, aorist_subj_act_3 du.
    conjugation!("κολυμβαω", 1, "~υ~αω", like Μετεκῑᾰθον;
    stem lemma: "~ῠ~- like μειδᾰω";
    stem imperfect: "~ῠ~- like μειδᾰω";
    stem future_ind_act_1_sg: "~ῠ~ησ- like ξυνναυμᾰχεω";
    stem aorist_ind_act_1_sg: "~ῠ~ησ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ῠ~ησ- like ξυνναυμᾰχεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    future_ind_act_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Δῐκειν: 1 word (δῐκειν). Like Ἐφᾰγον, except in 2 cells: ind_act_1 sg, aorist_subj_act_3 du.
    conjugation!("δῐκειν", 1, "~ειν", like Ἐφᾰγον;
    stem aorist_ind_act_1_sg: "~- like ἐπεφνον";
    stem aorist_subj_act_1_sg: "~- like εἰσερχομαι";
    ind_act_1: "~ειν", _, _;
    aorist_subj_act_3: _, derived, _;
    ),
    // Ὑπονοεω: 1 word (ὑπονοεω). Like Πεμπω, except in 82 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ὑπονοεω", 1, "ὑ~ο~εω", like Πεμπω;
    stem lemma: "~ο~- like ὑπονοεω";
    stem future_ind_act_1_sg: "~ο~ησ- like ὑπονοεω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like ὑπονοεω";
    stem aorist_subj_act_1_sg: "~ο~ησ- like ὑπονοεω";
    stem pass: "~ο~ηθ- like ὑπονοεω";
    stem perfect_ind_act_1_sg: "~ο%ε~ηκ- like ὑπονοεω";
    stem pluperfect_act: "~ε%ε~ηκ- like ὑπονοεω";
    stem pluperfect: "~ε%ε~η- like ὑπονοεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: "ῠ~ε~ουν", _, _;
    imperfect_act_2: "ῠ~ε~εις", "ῠ~ε~ειτον", "ῠ~ε~ειτε";
    imperfect_act_3: "ῠ~ε~ει", _, "ῠ~ε~ουν";
    imperfect_mid_1: "ῠ~ε~ουμην", _, "ῠ~ε~ουμεθᾰ";
    imperfect_mid_2: "ῠ~ε~ου", _, _;
    imperfect_mid_3: "ῠ~ε~ειτο", _, "ῠ~ε~ουντο";
    imperfect_pass_2: _, "ῠ~ε~εισθον", "ῠ~ε~εισθε";
    imperfect_pass_3: _, "ῠ~ε~εισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ῠ~ο~ηθησομαι", _, _;
    future_ind_pass_2: "ῠ~ο~ηθησῃ|ῠ~ο~ηθησει", _, _;
    future_ind_pass_3: _, "ῠ~ο~ηθησεσθον", _;
    aorist_ind_pass_1: "ῠ~ε~ηθην", _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "ῠ~ο%ε~ημαι", _, _;
    perfect_ind_mid_2: "ῠ~ο%ε~ησαι", "ῠ~ο%ε~ησθον", _;
    perfect_ind_mid_3: "ῠ~ο%ε~ηται", _, "ῠ~ο%ε~ηνται";
    perfect_ind_pass_1: _, _, "ῠ~ο%ε~ημεθᾰ";
    perfect_ind_pass_2: _, _, "ῠ~ο%ε~ησθε";
    perfect_subj_mid_1: _, _, "ῠ~ο%ε~ημένοι ὦμεν";
    perfect_subj_mid_2: "ῠ~ο%ε~ημένος ᾖς", "ῠ~ο%ε~ημένω ἦτον", "ῠ~ο%ε~ημένοι ἦτε";
    perfect_subj_mid_3: "ῠ~ο%ε~ημένος ᾖ", _, "ῠ~ο%ε~ημένοι ὦσῐ|ῠ~ο%ε~ημένοι ὦσῐν";
    perfect_subj_pass_1: "ῠ~ο%ε~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ῠ~ο%ε~ημένος εἴην", _, "ῠ~ο%ε~ημένοι εἴημεν";
    perfect_opt_mid_2: "ῠ~ο%ε~ημένος εἴης", "ῠ~ο%ε~ημένω εἴητον", "ῠ~ο%ε~ημένοι εἴητε";
    perfect_opt_mid_3: "ῠ~ο%ε~ημένος εἴη", "ῠ~ο%ε~ημένω εἰήτην", "ῠ~ο%ε~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: "ῠ~ο%ε~ησο", _, "ῠ~ο%ε~ησθε";
    perfect_imperative_mid_3: _, _, "ῠ~ο%ε~ησθων";
    perfect_imperative_pass_2: _, _, "ῠ~ο%ε~ησθε";
    perfect_imperative_pass_3: "ῠ~ο%ε~ησθω", "ῠ~ο%ε~ησθων", "ῠ~ο%ε~ησθων";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ῠ~ο%ε~ησθαι", _;
    participle_perf: _, _, "ῠ~ο%ε~ημενος";
    ),
    // Ἀντᾰγωνιζομαι: 1 word (ἀντᾰγωνιζομαι). Like Ἐπευχομαι, except in 77 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἀντᾰγωνιζομαι", 1, "~ᾰ~ιζομαι", like Ἐπευχομαι;
    stem imperfect: "~η~ῐζ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ᾰ~ῐ- like ὑποκοριζομαι";
    stem pass_: "~ᾰ~ῐσθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~η~ῐσ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~η~ῐσθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ῐσ- like ἑπομαι";
    stem pass: "~ᾰ~ῐσθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~η~ῐσ- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~η~ῐ- like σῠνᾰρπᾰζω";
    stem pluperfect: "~η~ῐ- like σῠνᾰρπᾰζω";
    ind_act_1: "~ᾰ~ιζομαι", _, _;
    ind_mid_1: "~ᾰ~ῐζομαι", _, "~ᾰ~ῐζομεθᾰ";
    ind_mid_2: "~ᾰ~ῐζῃ|~ᾰ~ῐζει", _, _;
    ind_mid_3: _, "~ᾰ~ῐζεσθον", _;
    ind_pass_2: _, "~ᾰ~ῐζεσθον", "~ᾰ~ῐζεσθε";
    ind_pass_3: "~ᾰ~ῐζεται", "~ᾰ~ῐζεσθον", "~ᾰ~ῐζονται";
    subj_mid_1: "~ᾰ~ῐζωμαι", _, "~ᾰ~ῐζωμεθᾰ";
    subj_mid_2: "~ᾰ~ῐζῃ", "~ᾰ~ῐζησθον", _;
    subj_mid_3: "~ᾰ~ῐζηται", _, "~ᾰ~ῐζωνται";
    subj_pass_2: "~ᾰ~ῐζῃ", _, "~ᾰ~ῐζησθε";
    opt_mid_1: "~ᾰ~ῐζοιμην", _, "~ᾰ~ῐζοιμεθᾰ";
    opt_mid_2: "~ᾰ~ῐζοιο", "~ᾰ~ῐζοισθον", "~ᾰ~ῐζοισθε";
    opt_mid_3: "~ᾰ~ῐζοιτο", "~ᾰ~ῐζοισθην", "~ᾰ~ῐζοιντο";
    present_imperative_mid_2: "~ᾰ~ῐζου", "~ᾰ~ῐζεσθον", "~ᾰ~ῐζεσθε";
    present_imperative_mid_3: "~ᾰ~ῐζεσθω", _, "~ᾰ~ῐζεσθων";
    present_imperative_pass_2: _, "~ᾰ~ῐζεσθον", "~ᾰ~ῐζεσθε";
    present_imperative_pass_3: _, "~ᾰ~ῐζεσθων", "~ᾰ~ῐζεσθων";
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~ᾰ~ῐζεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ᾰ~ῐζομενος";
    ),
    // Διπλᾰσῐοομαι: 1 word (διπλᾰσῐοομαι). Like Κορινθιαζομαι, except in 25 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("διπλᾰσῐοομαι", 1, "~ι~οομαι", like Κορινθιαζομαι;
    ind_act_1: "~ι~οομαι", _, _;
    ind_mid_1: "~ῐ~ουμαι", _, "~ῐ~ουμεθᾰ";
    ind_mid_2: "~ῐ~οι", _, _;
    ind_mid_3: _, "~ῐ~ουσθον", _;
    ind_pass_2: _, "~ῐ~ουσθον", "~ῐ~ουσθε";
    ind_pass_3: "~ῐ~ουται", "~ῐ~ουσθον", "~ῐ~ουνται";
    subj_mid_2: "~ῐ~οι", "~ῐ~ωσθον", _;
    subj_mid_3: "~ῐ~ωται", _, _;
    subj_pass_2: "~ῐ~οι", _, "~ῐ~ωσθε";
    present_imperative_mid_2: _, "~ῐ~ουσθον", "~ῐ~ουσθε";
    present_imperative_mid_3: "~ῐ~ουσθω", _, "~ῐ~ουσθων";
    present_imperative_pass_2: _, "~ῐ~ουσθον", "~ῐ~ουσθε";
    present_imperative_pass_3: _, "~ῐ~ουσθων", "~ῐ~ουσθων";
    infinitive_pres: _, _, "~ῐ~ουσθαι";
    participle_pres: _, _, "~ῐ~ουμενος";
    ),
    // Ἐξικνεομαι: 1 word (ἐξικνεομαι). Like Μᾰρνᾰμαι, except in 67 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἐξικνεομαι", 1, "~ικνεομαι", like Μᾰρνᾰμαι;
    stem imperfect: "~ῑκν- like ἡγεομαι";
    stem future_ind_act_1_sg: "~ῐξ- like εἰσερχομαι";
    stem aorist_ind_act_1_sg: "~ῑκ- like ὑπογῐγνομαι";
    stem aorist_subj_act_1_sg: "~ῐκ- like ὑπογῐγνομαι";
    ind_act_1: "~ικνεομαι", _, _;
    ind_mid_1: "~ῐκνουμαι", _, "~ῐκνουμεθᾰ";
    ind_mid_2: "~ῐκνει|~ῐκνῃ", _, _;
    ind_mid_3: _, "~ῐκνεισθον", _;
    ind_pass_2: _, "~ῐκνεισθον", "~ῐκνεισθε";
    ind_pass_3: "~ῐκνειται", "~ῐκνεισθον", "~ῐκνουνται";
    subj_mid_1: "~ῐκνωμαι", _, "~ῐκνωμεθᾰ";
    subj_mid_2: "~ῐκνῃ", "~ῐκνησθον", _;
    subj_mid_3: "~ῐκνηται", _, "~ῐκνωνται";
    subj_pass_2: "~ῐκνῃ", _, "~ῐκνησθε";
    opt_mid_1: "~ῐκνοιμην", _, "~ῐκνοιμεθᾰ";
    opt_mid_2: "~ῐκνοιο", "~ῐκνοισθον", "~ῐκνοισθε";
    opt_mid_3: "~ῐκνοιτο", "~ῐκνοισθην", "~ῐκνοιντο";
    present_imperative_mid_2: "~ῐκνου", "~ῐκνεισθον", "~ῐκνεισθε";
    present_imperative_mid_3: "~ῐκνεισθω", _, "~ῐκνεισθων";
    present_imperative_pass_2: _, "~ῐκνεισθον", "~ῐκνεισθε";
    present_imperative_pass_3: _, "~ῐκνεισθων", "~ῐκνεισθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "~ῑγμαι", _, _;
    perfect_ind_mid_2: "~ῑξαι", "~ῑχθον", _;
    perfect_ind_mid_3: "~ῑκται", _, "~ῑγᾰται";
    perfect_subj_mid_1: _, _, "~ῑγμένοι ὦμεν";
    perfect_subj_mid_2: "~ῑγμένος ᾖς", "~ῑγμένω ἦτον", "~ῑγμένοι ἦτε";
    perfect_subj_mid_3: "~ῑγμένος ᾖ", _, "~ῑγμένοι ὦσῐ|~ῑγμένοι ὦσῐν";
    perfect_opt_mid_1: "~ῑγμένος εἴην", _, "~ῑγμένοι εἴημεν";
    perfect_opt_mid_2: "~ῑγμένος εἴης", "~ῑγμένω εἴητον", "~ῑγμένοι εἴητε";
    perfect_opt_mid_3: "~ῑγμένος εἴη", "~ῑγμένω εἰήτην", "~ῑγμένοι εἴησᾰν";
    perfect_imperative_mid_2: "~ῑξο", _, "~ῑχθε";
    perfect_imperative_mid_3: _, _, "~ῑχθων";
    infinitive_pres: _, _, "~ῐκνεισθαι";
    participle_pres: _, _, "~ῐκνουμενος";
    ),
    // Καταπετροω: 1 word (καταπετροω). Like Λαλαγεω, except in 65 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("καταπετροω", 1, "~α~α~οω", like Λαλαγεω;
    stem lemma: "~ᾰ~ᾰ~- like γῡροω";
    stem imperfect: "~ᾰ~ε~ου- like καταπετροω";
    stem future_ind_act_1_sg: "~ᾰ~ᾰ~ωσ- like ποιεω";
    stem pass_: "~ᾰ~ᾰ~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ε~ωσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ε~ωθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ᾰ~ωσ- like ποιεω";
    stem pass: "~ᾰ~ᾰ~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ε~ωκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ε~ω- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ᾰ~ε~ω- like εὐλογεω";
    stem pluperfect_act: "~ᾰ~ε~ωκ- like εὐλογεω";
    stem pluperfect: "~ᾰ~ε~ω- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Λαλαχευομαι: 1 word (λαλαχευομαι). Like Ἀποστατεω, except in 62 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("λαλαχευομαι", 1, "~α~α~ομαι", like Ἀποστατεω;
    stem imperfect: "~ᾰ~ᾰ~- like λαλαχευομαι";
    stem pass_: "~ᾰ~ᾰ~θησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~θην- like ποιεω";
    stem pass: "~ᾰ~ᾰ~θ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ε~ᾰλᾰ~- like λαλαχευομαι";
    stem perfect_ind_mid_2_sg: "~ε~ᾰλᾰ~- like λαλαχευομαι";
    stem pluperfect: "~ε~ᾰλᾰ~- like λαλαχευομαι";
    ind_act_1: "~α~α~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_pass_1: "~ᾰ~ᾰ~ομαι", _, "~ᾰ~ᾰ~ομεθᾰ";
    ind_pass_2: "~ᾰ~ᾰ~ῃ|~ᾰ~ᾰ~ει", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~εσθε";
    ind_pass_3: "~ᾰ~ᾰ~εται", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~ονται";
    subj_act_1: derived, _, derived;
    subj_act_2: derived, derived, _;
    subj_act_3: derived, _, derived;
    subj_pass_1: "~ᾰ~ᾰ~ωμαι", _, "~ᾰ~ᾰ~ωμεθᾰ";
    subj_pass_2: "~ᾰ~ᾰ~ῃ", "~ᾰ~ᾰ~ησθον", "~ᾰ~ᾰ~ησθε";
    subj_pass_3: "~ᾰ~ᾰ~ηται", "~ᾰ~ᾰ~ησθον", "~ᾰ~ᾰ~ωνται";
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    opt_pass_1: "~ᾰ~ᾰ~οιμην", _, "~ᾰ~ᾰ~οιμεθᾰ";
    opt_pass_2: "~ᾰ~ᾰ~οιο", "~ᾰ~ᾰ~οισθον", "~ᾰ~ᾰ~οισθε";
    opt_pass_3: "~ᾰ~ᾰ~οιτο", "~ᾰ~ᾰ~οισθην", "~ᾰ~ᾰ~οιντο";
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_pass_2: "~ᾰ~ᾰ~ου", "~ᾰ~ᾰ~εσθον", "~ᾰ~ᾰ~εσθε";
    present_imperative_pass_3: "~ᾰ~ᾰ~εσθω", "~ᾰ~ᾰ~εσθων", "~ᾰ~ᾰ~εσθων";
    imperfect_act_1: derived, _, derived;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Μικρογρᾰφεω: 1 word (μικρογρᾰφεω). Like Διπλᾰσῐοομαι, except in 24 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, subj_mid_2 sg, ….
    conjugation!("μικρογρᾰφεω", 1, "~ι~εω", like Διπλᾰσῐοομαι;
    stem lemma: "~ῐ~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_3: derived, _, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Λῐνοστᾰτεω: 1 word (λῐνοστᾰτεω). Like Ἐπῐκᾰλεω, except in 45 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_act_3 du, ….
    conjugation!("λῐνοστᾰτεω", 1, "~ῐ~ᾰ~εω", like Ἐπῐκᾰλεω;
    stem imperfect: "~ι~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass_: "~ι~α~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ι~α~ηθην- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass: "~ι~α~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ελι~α~ηκ- like εὐλογεω";
    stem perfect_ind_mid_1_sg: "~ελι~α~η- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ελι~α~η- like εὐλογεω";
    stem pluperfect_act: "~ελι~α~ηκ- like σκοπεω";
    stem pluperfect: "~ελι~α~η- like σκοπεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_opt_act_2: _, _, derived;
    future_opt_act_3: _, _, derived;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Ἀδησᾰ: 1 word (ἀδησᾰ). Like Ἐφᾰγον, except in 3 cells: ind_act_1 sg, aorist_subj_act_3 du, perfect_ind_act_3 du.
    conjugation!("ἀδησᾰ", 1, "~σᾰ", like Ἐφᾰγον;
    stem aorist_ind_act_1_sg: "~σ- like ξυνναυμᾰχεω";
    stem aorist_subj_act_1_sg: "~σ- like ξυνναυμᾰχεω";
    stem perfect_ind_act_1_sg: "~κ- like εὐλογεω";
    ind_act_1: "~σᾰ", _, _;
    aorist_subj_act_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    ),
    // Ὑποκοριζομαι: 1 word (ὑποκοριζομαι). Like Κᾰτακειμαι, except in 33 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, subj_mid_1 sg, ….
    conjugation!("ὑποκοριζομαι", 1, "~ο~ιζομαι", like Κᾰτακειμαι;
    stem imperfect: "~ε~ῐζ- like ὑποκοριζομαι";
    stem future_ind_act_1_sg: "~ο~ῐ- like ὑποκοριζομαι";
    stem aorist_ind_act_1_sg: "~ε~ῐσ- like μηκᾰομαι";
    stem aorist_subj_act_1_sg: "~ο~ῐσ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~ο%ε~ῐσ- like ὑποκοριζομαι";
    stem pluperfect: "~ε%ε~ῐ- like ὑποκοριζομαι";
    ind_act_1: "~ο~ιζομαι", _, _;
    ind_mid_1: "~ο~ῐζομαι", _, "~ο~ῐζομεθᾰ";
    ind_mid_2: "~ο~ῐζῃ|~ο~ῐζει", _, _;
    ind_mid_3: _, "~ο~ῐζεσθον", _;
    subj_mid_1: "~ο~ῐζωμαι", _, "~ο~ῐζωμεθᾰ";
    subj_mid_2: "~ο~ῐζῃ", "~ο~ῐζησθον", _;
    subj_mid_3: "~ο~ῐζηται", _, "~ο~ῐζωνται";
    opt_mid_1: "~ο~ῐζοιμην", _, "~ο~ῐζοιμεθᾰ";
    opt_mid_2: "~ο~ῐζοιο", "~ο~ῐζοισθον", "~ο~ῐζοισθε";
    opt_mid_3: "~ο~ῐζοιτο", "~ο~ῐζοισθην", "~ο~ῐζοιντο";
    present_imperative_mid_2: "~ο~ῐζου", "~ο~ῐζεσθον", "~ο~ῐζεσθε";
    present_imperative_mid_3: "~ο~ῐζεσθω", _, "~ο~ῐζεσθων";
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: "~ο%ε~ῐσαι", "~ο%ε~ῐσθον", _;
    perfect_ind_mid_3: _, _, "~ο%ε~ῐδᾰται";
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: "~ο%ε~ῐσο", _, "~ο%ε~ῐσθε";
    perfect_imperative_mid_3: _, _, "~ο%ε~ῐσθων";
    ),
    // Ἰχᾰνᾰω: 1 word (ἰχᾰνᾰω). Like Μικρογρᾰφεω, except in 22 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἰχᾰνᾰω", 1, "~ᾰ~ᾰω", like Μικρογρᾰφεω;
    stem lemma: "~α~- like φοιτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Ᾰντᾰποκρῑνομαι: 1 word (ᾰντᾰποκρῑνομαι). Like Κᾰτακειμαι, except in 80 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ᾰντᾰποκρῑνομαι", 1, "ᾰ~ο~ῑνομαι", like Κᾰτακειμαι;
    stem imperfect: "~ε~ῑν- like ᾰντᾰποκρῑνομαι";
    stem future_ind_act_1_sg: "~ο~ῐν- like ᾰντᾰποκρῑνομαι";
    stem pass_: "~ο~ῐθησ- like ᾰντᾰποκρῑνομαι";
    stem aorist_subj_act_1_sg: "~ο~ῑν- like ᾰντᾰποκρῑνομαι";
    stem pass: "~ο~ῐθ- like ᾰντᾰποκρῑνομαι";
    ind_act_1: "ᾰ~ο~ῑνομαι", _, _;
    ind_mid_1: "ἀ~ο~ῑνομαι", _, "ἀ~ο~ῑνομεθᾰ";
    ind_mid_2: "ἀ~ο~ῑνῃ|ἀ~ο~ῑνει", _, _;
    ind_mid_3: _, "ἀ~ο~ῑνεσθον", _;
    ind_pass_2: _, "ἀ~ο~ῑνεσθον", "ἀ~ο~ῑνεσθε";
    ind_pass_3: "ἀ~ο~ῑνεται", "ἀ~ο~ῑνεσθον", "ἀ~ο~ῑνονται";
    subj_mid_1: "ἀ~ο~ῑνωμαι", _, "ἀ~ο~ῑνωμεθᾰ";
    subj_mid_2: "ἀ~ο~ῑνῃ", "ἀ~ο~ῑνησθον", _;
    subj_mid_3: "ἀ~ο~ῑνηται", _, "ἀ~ο~ῑνωνται";
    subj_pass_2: "ἀ~ο~ῑνῃ", _, "ἀ~ο~ῑνησθε";
    opt_mid_1: "ἀ~ο~ῑνοιμην", _, "ἀ~ο~ῑνοιμεθᾰ";
    opt_mid_2: "ἀ~ο~ῑνοιο", "ἀ~ο~ῑνοισθον", "ἀ~ο~ῑνοισθε";
    opt_mid_3: "ἀ~ο~ῑνοιτο", "ἀ~ο~ῑνοισθην", "ἀ~ο~ῑνοιντο";
    present_imperative_mid_2: "ἀ~ο~ῑνου", "ἀ~ο~ῑνεσθον", "ἀ~ο~ῑνεσθε";
    present_imperative_mid_3: "ἀ~ο~ῑνεσθω", _, "ἀ~ο~ῑνεσθων";
    present_imperative_pass_2: _, "ἀ~ο~ῑνεσθον", "ἀ~ο~ῑνεσθε";
    present_imperative_pass_3: _, "ἀ~ο~ῑνεσθων", "ἀ~ο~ῑνεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_ind_mid_1: "ἀ~ε~ῑνᾰμην", _, _;
    aorist_ind_mid_2: "ἀ~ε~ῑνω", "ἀ~ε~ῑνᾰσθον", _;
    aorist_ind_pass_1: "ἀ~ε~ῐθην", _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: "ἀ~ο%ε~ῐμαι", _, _;
    perfect_ind_mid_2: "ἀ~ο%ε~ῐσαι", "ἀ~ο%ε~ῐσθον", _;
    perfect_ind_mid_3: "ἀ~ο%ε~ῐται", _, "ἀ~ο%ε~ῐνται";
    perfect_ind_pass_1: _, _, "ἀ~ο%ε~ῐμεθᾰ";
    perfect_ind_pass_2: _, _, "ἀ~ο%ε~ῐσθε";
    perfect_subj_mid_1: _, _, "ἀ~ο%ε~ῐμένοι ὦμεν";
    perfect_subj_mid_2: "ἀ~ο%ε~ῐμένος ᾖς", "ἀ~ο%ε~ῐμένω ἦτον", "ἀ~ο%ε~ῐμένοι ἦτε";
    perfect_subj_mid_3: "ἀ~ο%ε~ῐμένος ᾖ", _, "ἀ~ο%ε~ῐμένοι ὦσῐ|ἀ~ο%ε~ῐμένοι ὦσῐν";
    perfect_subj_pass_1: "ἀ~ο%ε~ῐμένος ὦ", _, _;
    perfect_opt_mid_1: "ἀ~ο%ε~ῐμένος εἴην", _, "ἀ~ο%ε~ῐμένοι εἴημεν";
    perfect_opt_mid_2: "ἀ~ο%ε~ῐμένος εἴης", "ἀ~ο%ε~ῐμένω εἴητον", "ἀ~ο%ε~ῐμένοι εἴητε";
    perfect_opt_mid_3: "ἀ~ο%ε~ῐμένος εἴη", "ἀ~ο%ε~ῐμένω εἰήτην", "ἀ~ο%ε~ῐμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἀ~ο%ε~ῐσο", _, "ἀ~ο%ε~ῐσθε";
    perfect_imperative_mid_3: _, _, "ἀ~ο%ε~ῐσθων";
    perfect_imperative_pass_2: _, _, "ἀ~ο%ε~ῐσθε";
    perfect_imperative_pass_3: "ἀ~ο%ε~ῐσθω", "ἀ~ο%ε~ῐσθων", "ἀ~ο%ε~ῐσθων";
    infinitive_pres: _, _, "ἀ~ο~ῑνεσθαι";
    infinitive_perf: _, "ἀ~ο%ε~ῐσθαι", _;
    participle_pres: _, _, "ἀ~ο~ῑνομενος";
    participle_perf: _, _, "ἀ~ο%ε~ῐμενος";
    ),
    // Ὑπεκτιθεμαι: 1 word (ὑπεκτιθεμαι). Like Κᾰτακειμαι, except in 83 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ὑπεκτιθεμαι", 1, "~κτι~εμαι", like Κᾰτακειμαι;
    stem imperfect: "~ξε%ῐ~ε- like ὑπεκτιθεμαι";
    stem future_ind_act_1_sg: "~κ~ησ- like εἰσερχομαι";
    stem pass_: "~κ%ε~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ξετε~ην- like ἐλπω";
    stem pass: "~κτε~- like ὑπεκτιθεμαι";
    stem perfect_ind_mid_1_sg: "~κ%ε~ει- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~κ%ε~ει- like εὐλογεω";
    ind_act_1: "~κτι~εμαι", _, _;
    ind_mid_1: "~κ%ῐ~εμαι", _, "~κ%ῐ~εμεθᾰ";
    ind_mid_2: "~κ%ῐ~εσαι", _, _;
    ind_mid_3: _, "~κ%ῐ~εσθον", _;
    ind_pass_2: _, "~κ%ῐ~εσθον", "~κ%ῐ~εσθε";
    ind_pass_3: "~κ%ῐ~εται", "~κ%ῐ~εσθον", "~κ%ῐ~ενται";
    subj_mid_1: "~κ%ῐ~ωμαι", _, "~κ%ῐ~ωμεθᾰ";
    subj_mid_2: "~κ%ῐ~ῃ", "~κ%ῐ~ησθον", _;
    subj_mid_3: "~κ%ῐ~ηται", _, "~κ%ῐ~ωνται";
    subj_pass_2: "~κ%ῐ~ῃ", _, "~κ%ῐ~ησθε";
    opt_mid_1: "~κ%ῐ~ειμην", _, "~κ%ῐ~ειμεθᾰ|~κ%ῐ~οιμεθᾰ";
    opt_mid_2: "~κ%ῐ~ειο", "~κ%ῐ~εισθον|~κ%ῐ~οισθον", "~κ%ῐ~εισθε|~κ%ῐ~οισθε";
    opt_mid_3: "~κ%ῐ~ειτο|~κ%ῐ~οιτο", "~κ%ῐ~εισθην|~κ%ῐ~οισθην", "~κ%ῐ~ειντο|~κ%ῐ~οιντο";
    present_imperative_mid_2: "~κ%ῐ~εσο|~κ%ῐ~ου", "~κ%ῐ~εσθον", "~κ%ῐ~εσθε";
    present_imperative_mid_3: "~κ%ῐ~εσθω", _, "~κ%ῐ~εσθων";
    present_imperative_pass_2: _, "~κ%ῐ~εσθον", "~κ%ῐ~εσθε";
    present_imperative_pass_3: _, "~κ%ῐ~εσθων", "~κ%ῐ~εσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_ind_mid_1: "~ξε~εμην", _, _;
    aorist_ind_mid_2: "~ξε~ου", "~ξε~εσθον", _;
    aorist_subj_mid_1: _, _, "~κ~ωμεθᾰ";
    aorist_subj_mid_2: "~κ~ῃ", "~κ~ησθον", _;
    aorist_opt_mid_1: "~κ~ειμην", _, _;
    aorist_opt_mid_3: "~κ~ειτο|~κ~οιτο", _, _;
    aorist_imperative_mid_2: "~κ~ου", "~κ~εσθον", _;
    aorist_imperative_mid_3: _, _, "~κ~εσθων";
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
    infinitive_pres: _, _, "~κ%ῐ~εσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~κ%ῐ~εμενος";
    participle_aor: _, "~κ~εμενος", _;
    ),
    // Μᾰστῐγοω: 1 word (μᾰστῐγοω). Like Ἀποστατεω, except in 30 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("μᾰστῐγοω", 1, "~ᾰ~ῐ~οω", like Ἀποστατεω;
    stem lemma: "~α~ι~- like βουλευω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, derived;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    ),
    // Βᾰρβᾰροομαι: 1 word (βᾰρβᾰροομαι). Like Ἀποστατεω, except in 35 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("βᾰρβᾰροομαι", 1, "~ᾰ~ᾰροομ~ι", like Ἀποστατεω;
    stem aorist_ind_pass_1_sg: "~α~~ρωθην- like ποιεω";
    stem pass: "~α~~ρωθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~εβα~~ρω- like ὑποκοριζομαι";
    stem perfect_ind_mid_2_sg: "~εβα~~ρω- like δῐᾰσευομαι";
    ind_act_1: "~ᾰ~ᾰροομ~ι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, derived, _;
    subj_act_3: derived, _, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, derived;
    opt_act_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    imperfect_act_1: derived, _, derived;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: _, derived, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Ἐπιμιμνησκομαι: 1 word (ἐπιμιμνησκομαι). Like Κᾰτακειμαι, except in 72 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ἐπιμιμνησκομαι", 1, "~ιμι~σκομαι", like Κᾰτακειμαι;
    stem imperfect: "~ε%ῐ~σκ- like εἰσερχομαι";
    stem future_ind_act_1_sg: "~ῐ~σ- like εἰσερχομαι";
    stem pass_: "~ῐ~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ε~σ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ε~σθην- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ῐ~σ- like ἑπομαι";
    stem pass: "~ῐ~σθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῐ%ε~- like εὐλογεω";
    stem perfect_ind_mid_2_sg: "~ῐ%ε~- like εὐλογεω";
    ind_act_1: "~ιμι~σκομαι", _, _;
    ind_mid_1: "~ῐ%ῐ~σκομαι", _, "~ῐ%ῐ~σκομεθᾰ";
    ind_mid_2: "~ῐ%ῐ~σκῃ|~ῐ%ῐ~σκει", _, _;
    ind_mid_3: _, "~ῐ%ῐ~σκεσθον", _;
    ind_pass_2: _, "~ῐ%ῐ~σκεσθον", "~ῐ%ῐ~σκεσθε";
    ind_pass_3: "~ῐ%ῐ~σκεται", "~ῐ%ῐ~σκεσθον", "~ῐ%ῐ~σκονται";
    subj_mid_1: "~ῐ%ῐ~σκωμαι", _, "~ῐ%ῐ~σκωμεθᾰ";
    subj_mid_2: "~ῐ%ῐ~σκῃ", "~ῐ%ῐ~σκησθον", _;
    subj_mid_3: "~ῐ%ῐ~σκηται", _, "~ῐ%ῐ~σκωνται";
    subj_pass_2: "~ῐ%ῐ~σκῃ", _, "~ῐ%ῐ~σκησθε";
    opt_mid_1: "~ῐ%ῐ~σκοιμην", _, "~ῐ%ῐ~σκοιμεθᾰ";
    opt_mid_2: "~ῐ%ῐ~σκοιο", "~ῐ%ῐ~σκοισθον", "~ῐ%ῐ~σκοισθε";
    opt_mid_3: "~ῐ%ῐ~σκοιτο", "~ῐ%ῐ~σκοισθην", "~ῐ%ῐ~σκοιντο";
    present_imperative_mid_2: "~ῐ%ῐ~σκου", "~ῐ%ῐ~σκεσθον", "~ῐ%ῐ~σκεσθε";
    present_imperative_mid_3: "~ῐ%ῐ~σκεσθω", _, "~ῐ%ῐ~σκεσθων";
    present_imperative_pass_2: _, "~ῐ%ῐ~σκεσθον", "~ῐ%ῐ~σκεσθε";
    present_imperative_pass_3: _, "~ῐ%ῐ~σκεσθων", "~ῐ%ῐ~σκεσθων";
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
    infinitive_pres: _, _, "~ῐ%ῐ~σκεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ῐ%ῐ~σκομενος";
    ),
    // Εργεω: 1 word (εργεω). Like Τελεθω, except in 60 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("εργεω", 1, "ε~εω", like Τελεθω;
    ind_act_1: "ἐ~ω", _, "ἐ~ουμεν";
    ind_act_2: "ἐ~εις", "ἐ~ειτον", _;
    ind_act_3: "ἐ~ει", _, "ἐ~ουσῐ|ἐ~ουσῐν";
    ind_mid_1: "ἐ~ουμαι", _, "ἐ~ουμεθᾰ";
    ind_mid_2: "ἐ~ει|ἐ~ῃ", _, _;
    ind_mid_3: _, "ἐ~εισθον", _;
    ind_pass_2: _, "ἐ~εισθον", "ἐ~εισθε";
    ind_pass_3: "ἐ~ειται", "ἐ~εισθον", "ἐ~ουνται";
    subj_act_1: "ἐ~ω", _, "ἐ~ωμεν";
    subj_act_2: "ἐ~ῃς", _, _;
    subj_act_3: "ἐ~ῃ", "ἐ~ητον", "ἐ~ωσῐ|ἐ~ωσῐν";
    subj_mid_1: _, _, "ἐ~ωμεθᾰ";
    subj_mid_2: derived, "ἐ~ησθον", _;
    subj_mid_3: "ἐ~ηται", _, "ἐ~ωνται";
    subj_pass_1: "ἐ~ωμαι", _, _;
    subj_pass_2: _, _, "ἐ~ησθε";
    opt_act_1: "ἐ~οιην|ἐ~οιμῐ", _, "ἐ~οιμεν|ἐ~οιημεν";
    opt_act_2: "ἐ~οιης|ἐ~οις", "ἐ~οιτον|ἐ~οιητον", "ἐ~οιτε|ἐ~οιητε";
    opt_act_3: "ἐ~οιη|ἐ~οι", "ἐ~οιτην|ἐ~οιητην", "ἐ~οιεν|ἐ~οιησᾰν";
    opt_mid_1: "ἐ~οιμην", _, "ἐ~οιμεθᾰ";
    opt_mid_2: "ἐ~οιο", "ἐ~οισθον", "ἐ~οισθε";
    opt_mid_3: "ἐ~οιτο", "ἐ~οισθην", "ἐ~οιντο";
    present_imperative_act_2: "ἐ~ει", _, "ἐ~ειτε";
    present_imperative_act_3: _, _, "ἐ~ουντων";
    present_imperative_mid_2: "ἐ~ου", "ἐ~εισθον", "ἐ~εισθε";
    present_imperative_mid_3: _, _, "ἐ~εισθων";
    present_imperative_pass_2: _, "ἐ~εισθον", "ἐ~εισθε";
    present_imperative_pass_3: "ἐ~εισθω", "ἐ~εισθων", "ἐ~εισθων";
    infinitive_pres: "ἐ~ειν", _, "ἐ~εισθαι";
    participle_pres: "ἐ~ων", _, "ἐ~ουμενος";
    ),
    // Ᾰνθρωπεω: 1 word (ᾰνθρωπεω). Like Ἐρωτᾰω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ᾰνθρωπεω", 1, "ᾰ~εω", like Ἐρωτᾰω;
    stem lemma: "~- like ᾰνθρωπεω";
    stem imperfect: "~- like ᾰνθρωπεω";
    stem future_ind_act_1_sg: "~ησ- like ᾰνθρωπεω";
    stem pass_: "~ηθησ- like ᾰντᾰποκρῑνομαι";
    stem aorist_ind_act_1_sg: "~ησ- like ἐλπῐζω";
    stem aorist_subj_act_1_sg: "~ησ- like ᾰνθρωπεω";
    stem pass: "~ηθ- like ᾰντᾰποκρῑνομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐλπῐζω";
    stem perfect_ind_mid_1_sg: "~η- like ἐλπῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_3: derived, _, _;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    ),
    // Εισκᾰτοικεω: 1 word (εισκᾰτοικεω). Like Πεμπω, except in 76 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("εισκᾰτοικεω", 1, "ε~οι~εω", like Πεμπω;
    stem lemma: "~οι~- like ερεω";
    stem future_ind_act_1_sg: "~οι~ησ- like εισκᾰτοικεω";
    stem pass_: "~οι~ηθησ- like εισκᾰτοικεω";
    stem aorist_ind_act_1_sg: "~ῳ~ησ- like εισκᾰτοικεω";
    stem aorist_subj_act_1_sg: "~οι~ησ- like εισκᾰτοικεω";
    stem pass: "~οι~ηθ- like εισκᾰτοικεω";
    stem perfect_ind_act_1_sg: "~ῳ~ηκ- like εισκᾰτοικεω";
    stem perfect_ind_mid_2_sg: "~ῳ~η- like επῐλῡω";
    stem pluperfect_act: "~ῳ~ηκ- like εισκᾰτοικεω";
    stem pluperfect: "~ῳ~η- like επῐλῡω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: "ἑ~ῳ~ουν", _, _;
    imperfect_act_2: "ἑ~ῳ~εις", "ἑ~ῳ~ειτον", "ἑ~ῳ~ειτε";
    imperfect_act_3: "ἑ~ῳ~ει", _, "ἑ~ῳ~ουν";
    imperfect_mid_1: "ἑ~ῳ~ουμην", _, "ἑ~ῳ~ουμεθᾰ";
    imperfect_mid_2: "ἑ~ῳ~ου", _, _;
    imperfect_mid_3: "ἑ~ῳ~ειτο", _, "ἑ~ῳ~ουντο";
    imperfect_pass_2: _, "ἑ~ῳ~εισθον", "ἑ~ῳ~εισθε";
    imperfect_pass_3: _, "ἑ~ῳ~εισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_1: "ἑ~ῳ~ηθην", _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "ἑ~ῳ~ημαι", _, _;
    perfect_ind_mid_3: "ἑ~ῳ~ηται", derived, _;
    perfect_ind_pass_1: _, _, "ἑ~ῳ~ημεθᾰ";
    perfect_ind_pass_2: derived, derived, _;
    perfect_ind_pass_3: _, derived, derived;
    perfect_subj_mid_1: _, _, "ἑ~ῳ~ημένοι ὦμεν";
    perfect_subj_mid_2: "ἑ~ῳ~ημένος ᾖς", "ἑ~ῳ~ημένω ἦτον", "ἑ~ῳ~ημένοι ἦτε";
    perfect_subj_mid_3: "ἑ~ῳ~ημένος ᾖ", _, "ἑ~ῳ~ημένοι ὦσῐ|ἑ~ῳ~ημένοι ὦσῐν";
    perfect_subj_pass_1: "ἑ~ῳ~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ἑ~ῳ~ημένος εἴην", _, "ἑ~ῳ~ημένοι εἴημεν";
    perfect_opt_mid_2: "ἑ~ῳ~ημένος εἴης", "ἑ~ῳ~ημένω εἴητον", "ἑ~ῳ~ημένοι εἴητε";
    perfect_opt_mid_3: "ἑ~ῳ~ημένος εἴη", "ἑ~ῳ~ημένω εἰήτην", "ἑ~ῳ~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "ἑ~ῳ~ημενος";
    ),
    // Εκπλεω: 1 word (εκπλεω). Like Λλῡμῐ, except in 111 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("εκπλεω", 1, "εκ~ω", like Λλῡμῐ;
    stem aorist_ind_act_1_sg: "~υσ- like εκπλεω";
    stem aorist_ind_pass_1_sg: "~υσθην- like εκπλεω";
    stem aorist_subj_act_1_sg: "~υσ- like εκπλεω";
    stem pass: "~υσθ- like εκπλεω";
    stem perfect_ind_act_1_sg: "~υκ- like εκπλεω";
    ind_act_1: "ἐκ~ω", _, "ἐκ~ομεν";
    ind_act_2: "ἐκ~ις", "ἐκ~ιτον", _;
    ind_act_3: "ἐκ~ι", _, "ἐκ~ουσῐ|ἐκ~ουσῐν";
    ind_mid_1: "ἐκ~ομαι", _, "ἐκ~ομεθᾰ";
    ind_mid_3: _, "ἐκ~ισθον", _;
    ind_pass_2: _, "ἐκ~ισθον", "ἐκ~ισθε";
    ind_pass_3: "ἐκ~ιται", "ἐκ~ισθον", "ἐκ~ονται";
    subj_act_1: "ἐκ~ω", _, "ἐκ~ωμεν";
    subj_act_2: "ἐκ~ῃς", _, _;
    subj_act_3: "ἐκ~ῃ", "ἐκ~ητον", "ἐκ~ωσῐ|ἐκ~ωσῐν";
    subj_mid_1: _, _, "ἐκ~ωμεθᾰ";
    subj_mid_2: _, "ἐκ~ησθον", _;
    subj_mid_3: "ἐκ~ηται", _, "ἐκ~ωνται";
    subj_pass_1: "ἐκ~ωμαι", _, _;
    subj_pass_2: _, _, "ἐκ~ησθε";
    opt_act_1: "ἐκ~οιμῐ", _, "ἐκ~οιμεν";
    opt_act_2: "ἐκ~οις", "ἐκ~οιτον", "ἐκ~οιτε";
    opt_act_3: "ἐκ~οι", "ἐκ~οιτην", "ἐκ~οιεν";
    opt_mid_1: "ἐκ~οιμην", _, "ἐκ~οιμεθᾰ";
    opt_mid_2: "ἐκ~οιο", "ἐκ~οισθον", "ἐκ~οισθε";
    opt_mid_3: "ἐκ~οιτο", "ἐκ~οισθην", "ἐκ~οιντο";
    present_imperative_act_2: "ἐκ~ι", _, "ἐκ~ιτε";
    present_imperative_act_3: _, _, "ἐκ~οντων";
    present_imperative_mid_2: "ἐκ~ου", "ἐκ~ισθον", "ἐκ~ισθε";
    present_imperative_mid_3: _, _, "ἐκ~εσθων";
    present_imperative_pass_2: _, "ἐκ~ισθον", "ἐκ~ισθε";
    present_imperative_pass_3: "ἐκ~ισθω", "ἐκ~ισθων", "ἐκ~εσθων";
    imperfect_act_1: "ἐξε~ον", _, _;
    imperfect_act_2: "ἐξε~ις", "ἐξε~ιτον", "ἐξε~ιτε";
    imperfect_act_3: "ἐξε~ι|ἐξε~ιν", _, "ἐξε~ον";
    imperfect_mid_1: "ἐξε~ομην", _, "ἐξε~ομεθᾰ";
    imperfect_mid_2: "ἐξε~ου", _, _;
    imperfect_mid_3: "ἐξε~ιτο", _, "ἐξε~οντο";
    imperfect_pass_2: _, "ἐξε~ισθον", "ἐξε~ισθε";
    imperfect_pass_3: _, "ἐξε~ισθην", _;
    future_ind_mid_1: "ἐκ~υσομαι", _, _;
    future_ind_mid_2: "ἐκ~υσῃ|ἐκ~υσει", "ἐκ~υσεσθον", _;
    future_ind_mid_3: "ἐκ~υσεται", _, _;
    future_opt_mid_1: "ἐκ~υσοιμην", _, _;
    future_opt_mid_3: "ἐκ~υσοιτο", _, _;
    aorist_subj_act_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: "ἐκ%ε~υσμαι", _, _;
    perfect_ind_mid_2: "ἐκ%ε~υσαι", "ἐκ%ε~υσθον", _;
    perfect_ind_mid_3: "ἐκ%ε~υσται", _, "ἐκ%ε~υσᾰται";
    perfect_ind_pass_1: _, _, "ἐκ%ε~υσμεθᾰ";
    perfect_ind_pass_2: _, _, "ἐκ%ε~υσθε";
    perfect_subj_mid_1: _, _, "ἐκ%ε~υσμένοι ὦμεν";
    perfect_subj_mid_2: "ἐκ%ε~υσμένος ᾖς", "ἐκ%ε~υσμένω ἦτον", "ἐκ%ε~υσμένοι ἦτε";
    perfect_subj_mid_3: "ἐκ%ε~υσμένος ᾖ", _, "ἐκ%ε~υσμένοι ὦσῐ|ἐκ%ε~υσμένοι ὦσῐν";
    perfect_subj_pass_1: "ἐκ%ε~υσμένος ὦ", _, _;
    perfect_opt_mid_1: "ἐκ%ε~υσμένος εἴην", _, "ἐκ%ε~υσμένοι εἴημεν";
    perfect_opt_mid_2: "ἐκ%ε~υσμένος εἴης", "ἐκ%ε~υσμένω εἴητον", "ἐκ%ε~υσμένοι εἴητε";
    perfect_opt_mid_3: "ἐκ%ε~υσμένος εἴη", "ἐκ%ε~υσμένω εἰήτην", "ἐκ%ε~υσμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ἐκ%ε~υσο", _, "ἐκ%ε~υσθε";
    perfect_imperative_mid_3: _, _, "ἐκ%ε~υσθων";
    perfect_imperative_pass_2: _, _, "ἐκ%ε~υσθε";
    perfect_imperative_pass_3: "ἐκ%ε~υσθω", "ἐκ%ε~υσθων", "ἐκ%ε~υσθων";
    infinitive_pres: "ἐκ~ιν", _, "ἐκ~ισθαι";
    infinitive_perf: _, "ἐκ%ε~υσθαι", _;
    participle_pres: "ἐκ~ων", _, "ἐκ~ομενος";
    participle_perf: _, _, "ἐκ%ε~υσμενος";
    ),
    // Δειδῐᾰ: 1 word (δειδῐᾰ). Like Μετεκῑᾰθον, except in 5 cells: ind_act_1 sg, aorist_subj_act_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, perfect_ind_act_3 du.
    conjugation!("δειδῐᾰ", 1, "~~δῐᾰ", like Μετεκῑᾰθον;
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_subj_act_1_sg: "~~σ- like ποιεω";
    stem perfect_ind_act_1_sg: "~δο~κ- like εὐλογεω";
    ind_act_1: "~~δῐᾰ", _, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_3: _, derived, _;
    ),
    // Λανθανομαι: 1 word (λανθανομαι). Like Μᾰστῐγοω, except in 22 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λανθανομαι", 1, "~α~α~ομαι", like Μᾰστῐγοω;
    stem lemma: "~ᾰ~ᾰ~- like βουλευω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, derived, _;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Τρᾰπω: 1 word (τρᾰπω). Like Λλῡμῐ, except in 6 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_3 du, future_ind_mid_3 du.
    conjugation!("τρᾰπω", 1, "~ᾰπω", like Λλῡμῐ;
    stem future_ind_act_1_sg: "~αψ- like τρᾰπω";
    ind_act_1: "~ᾰπω", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
];
