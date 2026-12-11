//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~εω`, `ποιεω`: the stem and `εω`). A stem in two pieces (`~~πω`, `πεμπω`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `%`
//! is the first letter of the stem piece after it (reduplication: `%ε~σται`, of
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
    /// Like `ποιεω`: 206 words.
    Ποιεω,
    /// Like `μελλω`: 184 words.
    Μελλω,
    /// Like `βουλευω`: 125 words.
    Βουλευω,
    /// Like `ἀξῐοω`: 87 words.
    Ἀξῐοω,
    /// Like `λεγομαι`: 71 words.
    Λεγομαι,
    /// Like `χρημᾰτῐζω`: 70 words.
    Χρημᾰτῐζω,
    /// Like `σκοπεω`: 52 words.
    Σκοπεω,
    /// Like `φοιτᾰω`: 47 words.
    Φοιτᾰω,
    /// Like `δῐκᾰζω`: 41 words.
    Δῐκᾰζω,
    /// Like `τᾰσσω`: 36 words.
    Τᾰσσω,
    /// Like `πειρᾰζω`: 34 words.
    Πειρᾰζω,
    /// Like `ληγω`: 30 words.
    Ληγω,
    /// Like `ψηφῐζω`: 29 words.
    Ψηφῐζω,
    /// Like `στᾰζω`: 24 words.
    Στᾰζω,
    /// Like `ποικιλλω`: 23 words.
    Ποικιλλω,
    /// Like `ᾰφερω`: 23 words.
    Ᾰφερω,
    /// Like `δαμνημῐ`: 19 words.
    Δαμνημῐ,
    /// Like `νῑκαω`: 19 words.
    Νῑκαω,
    /// Like `ὀρχεομαι`: 18 words.
    Ὀρχεομαι,
    /// Like `πεμπω`: 17 words.
    Πεμπω,
    /// Like `πρεσβευω`: 16 words.
    Πρεσβευω,
    /// Like `χᾰλεπτω`: 15 words.
    Χᾰλεπτω,
    /// Like `θωᾰω`: 15 words.
    Θωᾰω,
    /// Like `πῠρσαινω`: 15 words.
    Πῠρσαινω,
    /// Like `σειω`: 15 words.
    Σειω,
    /// Like `ρρεω`: 14 words.
    Ρρεω,
    /// Like `μηκᾰομαι`: 14 words.
    Μηκᾰομαι,
    /// Like `δῐωκω`: 14 words.
    Δῐωκω,
    /// Like `λογῐζομαι`: 13 words.
    Λογῐζομαι,
    /// Like `εὐλογεω`: 13 words.
    Εὐλογεω,
    /// Like `πορσῡνω`: 13 words.
    Πορσῡνω,
    /// Like `σημαινω`: 13 words.
    Σημαινω,
    /// Like `σκᾰνδᾰλῐζω`: 12 words.
    Σκᾰνδᾰλῐζω,
    /// Like `ζευγνῡμῐ`: 12 words.
    Ζευγνῡμῐ,
    /// Like `ζωννῡμῐ`: 12 words.
    Ζωννῡμῐ,
    /// Like `σῑνομαι`: 12 words.
    Σῑνομαι,
    /// Like `αἰθω`: 12 words.
    Αἰθω,
    /// Like `βᾰδιζω`: 12 words.
    Βᾰδιζω,
    /// Like `λῡω`: 11 words.
    Λῡω,
    /// Like `ὁμᾰρτεω`: 10 words.
    Ὁμᾰρτεω,
    /// Like `σοφῐζω`: 10 words.
    Σοφῐζω,
    /// Like `σπευδω`: 10 words.
    Σπευδω,
    /// Like `μνημονευω`: 9 words.
    Μνημονευω,
    /// Like `χραω`: 9 words.
    Χραω,
    /// Like `βδᾰλλω`: 9 words.
    Βδᾰλλω,
    /// Like `ἐνᾰντῐοομαι`: 8 words.
    Ἐνᾰντῐοομαι,
    /// Like `πλᾰσσω`: 8 words.
    Πλᾰσσω,
    /// Like `ναιρεω`: 8 words.
    Ναιρεω,
    /// Like `ἐπερχομαι`: 8 words.
    Ἐπερχομαι,
    /// Like `ἀνῐστημῐ`: 8 words.
    Ἀνῐστημῐ,
    /// Like `τειρω`: 8 words.
    Τειρω,
    /// Like `τελλω`: 8 words.
    Τελλω,
    /// Like `νεμω`: 8 words.
    Νεμω,
    /// Like `ψῑλοω`: 7 words.
    Ψῑλοω,
    /// Like `ἀλῠω`: 7 words.
    Ἀλῠω,
    /// Like `εἰρω`: 7 words.
    Εἰρω,
    /// Like `φειδομαι`: 7 words.
    Φειδομαι,
    /// Like `πληττω`: 7 words.
    Πληττω,
    /// Like `εὐφραινω`: 6 words.
    Εὐφραινω,
    /// Like `λοιπογρᾰφεω`: 6 words.
    Λοιπογρᾰφεω,
    /// Like `θρῠπτω`: 6 words.
    Θρῠπτω,
    /// Like `νῑημῐ`: 6 words.
    Νῑημῐ,
    /// Like `πειρᾰω`: 6 words.
    Πειρᾰω,
    /// Like `δαινῡμῐ`: 6 words.
    Δαινῡμῐ,
    /// Like `περαινω`: 6 words.
    Περαινω,
    /// Like `λᾰγοθηρεω`: 6 words.
    Λᾰγοθηρεω,
    /// Like `βῐᾰζομαι`: 6 words.
    Βῐᾰζομαι,
    /// Like `δηλεομαι`: 6 words.
    Δηλεομαι,
    /// Like `βδεω`: 5 words.
    Βδεω,
    /// Like `τρεπω`: 5 words.
    Τρεπω,
    /// Like `μᾰρτῠρεω`: 5 words.
    Μᾰρτῠρεω,
    /// Like `ῐλᾰμβᾰνω`: 5 words.
    Ῐλᾰμβᾰνω,
    /// Like `εἰμῐ`: 5 words.
    Εἰμῐ,
    /// Like `σειμι`: 5 words.
    Σειμι,
    /// Like `κορινθιαζομαι`: 5 words.
    Κορινθιαζομαι,
    /// Like `ξηραινω`: 5 words.
    Ξηραινω,
    /// Like `ᾰκᾰλεω`: 5 words.
    Ᾰκᾰλεω,
    /// Like `βαινω`: 5 words.
    Βαινω,
    /// Like `κοπτω`: 5 words.
    Κοπτω,
    /// Like `λειβω`: 5 words.
    Λειβω,
    /// Like `σκηπτω`: 5 words.
    Σκηπτω,
    /// Like `κηδευω`: 5 words.
    Κηδευω,
    /// Like `θλαω`: 4 words.
    Θλαω,
    /// Like `μηκᾰομαι`: 4 words.
    Μηκᾰομαι2,
    /// Like `κτῐζω`: 4 words.
    Κτῐζω,
    /// Like `ἀνᾰπτω`: 4 words.
    Ἀνᾰπτω,
    /// Like `σταθμαω`: 4 words.
    Σταθμαω,
    /// Like `ἐκκᾰλεω`: 4 words.
    Ἐκκᾰλεω,
    /// Like `μαχομαι`: 4 words.
    Μαχομαι,
    /// Like `κυκλοω`: 4 words.
    Κυκλοω,
    /// Like `ψᾱω`: 4 words.
    Ψᾱω,
    /// Like `ἐνῐστημῐ`: 4 words.
    Ἐνῐστημῐ,
    /// Like `βᾰθῠνω`: 4 words.
    Βᾰθῠνω,
    /// Like `κολᾰπτω`: 4 words.
    Κολᾰπτω,
    /// Like `στεινω`: 4 words.
    Στεινω,
    /// Like `φρᾰζω`: 3 words.
    Φρᾰζω,
    /// Like `ἐργω`: 3 words.
    Ἐργω,
    /// Like `εὐλαβεομαι`: 3 words.
    Εὐλαβεομαι,
    /// Like `ἰαινω`: 3 words.
    Ἰαινω,
    /// Like `γρᾰφω`: 3 words.
    Γρᾰφω,
    /// Like `πῑαινω`: 3 words.
    Πῑαινω,
    /// Like `ἐρωτᾰω`: 3 words.
    Ἐρωτᾰω,
    /// Like `ἀνᾰζω`: 3 words.
    Ἀνᾰζω,
    /// Like `ἐπαινεω`: 3 words.
    Ἐπαινεω,
    /// Like `γελᾰω`: 3 words.
    Γελᾰω,
    /// Like `μᾰρνᾰμαι`: 3 words.
    Μᾰρνᾰμαι,
    /// Like `νεκραγωγεω`: 3 words.
    Νεκραγωγεω,
    /// Like `κῠβισταω`: 3 words.
    Κῠβισταω,
    /// Like `φλῡω`: 3 words.
    Φλῡω,
    /// Like `γκειμαι`: 3 words.
    Γκειμαι,
    /// Like `θλῑβω`: 3 words.
    Θλῑβω,
    /// Like `κᾰτεχω`: 3 words.
    Κᾰτεχω,
    /// Like `ἀφῐστημῐ`: 3 words.
    Ἀφῐστημῐ,
    /// Like `δρᾰσσομαι`: 3 words.
    Δρᾰσσομαι,
    /// Like `προορῐζω`: 3 words.
    Προορῐζω,
    /// Like `φῡρω`: 3 words.
    Φῡρω,
    /// Like `θῡμῐαω`: 3 words.
    Θῡμῐαω,
    /// Like `τρωγλοδῠτεω`: 3 words.
    Τρωγλοδῠτεω,
    /// Like `ῐκᾰλεω`: 3 words.
    Ῐκᾰλεω,
    /// Like `περιειμι`: 3 words.
    Περιειμι,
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
    /// Like `λαλαγεω`: 2 words.
    Λαλαγεω,
    /// Like `ξυνναυμᾰχεω`: 2 words.
    Ξυνναυμᾰχεω,
    /// Like `επῐλῡω`: 2 words.
    Επῐλῡω,
    /// Like `στερεω`: 1 word.
    Στερεω,
    /// Like `ὀτρῡνω`: 1 word.
    Ὀτρῡνω,
    /// Like `ἡκω`: 1 word.
    Ἡκω,
    /// Like `αἰσθᾰνομαι`: 1 word.
    Αἰσθᾰνομαι,
    /// Like `τρυπαω`: 1 word.
    Τρυπαω,
    /// Like `μειδᾰω`: 1 word.
    Μειδᾰω,
    /// Like `σῠμμᾰχομαι`: 1 word.
    Σῠμμᾰχομαι,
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
    /// Like `ἀρῐθμεω`: 1 word.
    Ἀρῐθμεω,
    /// Like `μηχᾰνορρᾰφεω`: 1 word.
    Μηχᾰνορρᾰφεω,
    /// Like `δειμᾰτοω`: 1 word.
    Δειμᾰτοω,
    /// Like `κορυσσω`: 1 word.
    Κορυσσω,
    /// Like `κεκᾰδον`: 1 word.
    Κεκᾰδον,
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
    /// Like `ἐπᾰνερχομαι`: 1 word.
    Ἐπᾰνερχομαι,
    /// Like `κιδνᾰμαι`: 1 word.
    Κιδνᾰμαι,
    /// Like `κολυμβαω`: 1 word.
    Κολυμβαω,
    /// Like `δῐκειν`: 1 word.
    Δῐκειν,
    /// Like `ὑπονοεω`: 1 word.
    Ὑπονοεω,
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
    /// Like `ἰχᾰνᾰω`: 1 word.
    Ἰχᾰνᾰω,
    /// Like `μᾰστῐγοω`: 1 word.
    Μᾰστῐγοω,
    /// Like `βᾰρβᾰροομαι`: 1 word.
    Βᾰρβᾰροομαι,
    /// Like `ᾰχρονῐζομαι`: 1 word.
    Ᾰχρονῐζομαι,
    /// Like `εκῑᾰθον`: 1 word.
    Εκῑᾰθον,
    /// Like `ῐστᾰμαι`: 1 word.
    Ῐστᾰμαι,
    /// Like `ᾰκλαω`: 1 word.
    Ᾰκλαω,
    /// Like `ιστεω`: 1 word.
    Ιστεω,
    /// Like `εισκᾰτοικεω`: 1 word.
    Εισκᾰτοικεω,
    /// Like `ᾰβοαω`: 1 word.
    Ᾰβοαω,
    /// Like `ισκεπτομαι`: 1 word.
    Ισκεπτομαι,
    /// Like `δειδῐᾰ`: 1 word.
    Δειδῐᾰ,
    /// Like `λανθανομαι`: 1 word.
    Λανθανομαι,
    /// Like `τρᾰπω`: 1 word.
    Τρᾰπω,
    /// Like `ασκηνοω`: 1 word.
    Ασκηνοω,
    /// Like `ᾰποκρῑνομαι`: 1 word.
    Ᾰποκρῑνομαι,
    /// Like `ιμιμνησκομαι`: 1 word.
    Ιμιμνησκομαι,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 226] = [
        Conjugation::Ποιεω,
        Conjugation::Μελλω,
        Conjugation::Βουλευω,
        Conjugation::Ἀξῐοω,
        Conjugation::Λεγομαι,
        Conjugation::Χρημᾰτῐζω,
        Conjugation::Σκοπεω,
        Conjugation::Φοιτᾰω,
        Conjugation::Δῐκᾰζω,
        Conjugation::Τᾰσσω,
        Conjugation::Πειρᾰζω,
        Conjugation::Ληγω,
        Conjugation::Ψηφῐζω,
        Conjugation::Στᾰζω,
        Conjugation::Ποικιλλω,
        Conjugation::Ᾰφερω,
        Conjugation::Δαμνημῐ,
        Conjugation::Νῑκαω,
        Conjugation::Ὀρχεομαι,
        Conjugation::Πεμπω,
        Conjugation::Πρεσβευω,
        Conjugation::Χᾰλεπτω,
        Conjugation::Θωᾰω,
        Conjugation::Πῠρσαινω,
        Conjugation::Σειω,
        Conjugation::Ρρεω,
        Conjugation::Μηκᾰομαι,
        Conjugation::Δῐωκω,
        Conjugation::Λογῐζομαι,
        Conjugation::Εὐλογεω,
        Conjugation::Πορσῡνω,
        Conjugation::Σημαινω,
        Conjugation::Σκᾰνδᾰλῐζω,
        Conjugation::Ζευγνῡμῐ,
        Conjugation::Ζωννῡμῐ,
        Conjugation::Σῑνομαι,
        Conjugation::Αἰθω,
        Conjugation::Βᾰδιζω,
        Conjugation::Λῡω,
        Conjugation::Ὁμᾰρτεω,
        Conjugation::Σοφῐζω,
        Conjugation::Σπευδω,
        Conjugation::Μνημονευω,
        Conjugation::Χραω,
        Conjugation::Βδᾰλλω,
        Conjugation::Ἐνᾰντῐοομαι,
        Conjugation::Πλᾰσσω,
        Conjugation::Ναιρεω,
        Conjugation::Ἐπερχομαι,
        Conjugation::Ἀνῐστημῐ,
        Conjugation::Τειρω,
        Conjugation::Τελλω,
        Conjugation::Νεμω,
        Conjugation::Ψῑλοω,
        Conjugation::Ἀλῠω,
        Conjugation::Εἰρω,
        Conjugation::Φειδομαι,
        Conjugation::Πληττω,
        Conjugation::Εὐφραινω,
        Conjugation::Λοιπογρᾰφεω,
        Conjugation::Θρῠπτω,
        Conjugation::Νῑημῐ,
        Conjugation::Πειρᾰω,
        Conjugation::Δαινῡμῐ,
        Conjugation::Περαινω,
        Conjugation::Λᾰγοθηρεω,
        Conjugation::Βῐᾰζομαι,
        Conjugation::Δηλεομαι,
        Conjugation::Βδεω,
        Conjugation::Τρεπω,
        Conjugation::Μᾰρτῠρεω,
        Conjugation::Ῐλᾰμβᾰνω,
        Conjugation::Εἰμῐ,
        Conjugation::Σειμι,
        Conjugation::Κορινθιαζομαι,
        Conjugation::Ξηραινω,
        Conjugation::Ᾰκᾰλεω,
        Conjugation::Βαινω,
        Conjugation::Κοπτω,
        Conjugation::Λειβω,
        Conjugation::Σκηπτω,
        Conjugation::Κηδευω,
        Conjugation::Θλαω,
        Conjugation::Μηκᾰομαι2,
        Conjugation::Κτῐζω,
        Conjugation::Ἀνᾰπτω,
        Conjugation::Σταθμαω,
        Conjugation::Ἐκκᾰλεω,
        Conjugation::Μαχομαι,
        Conjugation::Κυκλοω,
        Conjugation::Ψᾱω,
        Conjugation::Ἐνῐστημῐ,
        Conjugation::Βᾰθῠνω,
        Conjugation::Κολᾰπτω,
        Conjugation::Στεινω,
        Conjugation::Φρᾰζω,
        Conjugation::Ἐργω,
        Conjugation::Εὐλαβεομαι,
        Conjugation::Ἰαινω,
        Conjugation::Γρᾰφω,
        Conjugation::Πῑαινω,
        Conjugation::Ἐρωτᾰω,
        Conjugation::Ἀνᾰζω,
        Conjugation::Ἐπαινεω,
        Conjugation::Γελᾰω,
        Conjugation::Μᾰρνᾰμαι,
        Conjugation::Νεκραγωγεω,
        Conjugation::Κῠβισταω,
        Conjugation::Φλῡω,
        Conjugation::Γκειμαι,
        Conjugation::Θλῑβω,
        Conjugation::Κᾰτεχω,
        Conjugation::Ἀφῐστημῐ,
        Conjugation::Δρᾰσσομαι,
        Conjugation::Προορῐζω,
        Conjugation::Φῡρω,
        Conjugation::Θῡμῐαω,
        Conjugation::Τρωγλοδῠτεω,
        Conjugation::Ῐκᾰλεω,
        Conjugation::Περιειμι,
        Conjugation::Ερεω,
        Conjugation::Θρεομαι,
        Conjugation::Κηρῡσσω,
        Conjugation::Φᾰρμᾰσσω,
        Conjugation::Πλᾰναω,
        Conjugation::Ἐκφερω,
        Conjugation::Ἐφᾰγον,
        Conjugation::Εἰδον,
        Conjugation::Πτᾰρνῠμαι,
        Conjugation::Ξυμπολεμεω,
        Conjugation::Λαλαγεω,
        Conjugation::Ξυνναυμᾰχεω,
        Conjugation::Επῐλῡω,
        Conjugation::Στερεω,
        Conjugation::Ὀτρῡνω,
        Conjugation::Ἡκω,
        Conjugation::Αἰσθᾰνομαι,
        Conjugation::Τρυπαω,
        Conjugation::Μειδᾰω,
        Conjugation::Σῠμμᾰχομαι,
        Conjugation::Κᾰθημαι,
        Conjugation::Χρη,
        Conjugation::Ἠλθον,
        Conjugation::Ἀρνυμαι,
        Conjugation::Ἐπεφνον,
        Conjugation::Πεπνῡμαι,
        Conjugation::Περνημῐ,
        Conjugation::Ἀρῐθμεω,
        Conjugation::Μηχᾰνορρᾰφεω,
        Conjugation::Δειμᾰτοω,
        Conjugation::Κορυσσω,
        Conjugation::Κεκᾰδον,
        Conjugation::Χᾰριζω,
        Conjugation::Τελεθω,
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
        Conjugation::Ἐπᾰνερχομαι,
        Conjugation::Κιδνᾰμαι,
        Conjugation::Κολυμβαω,
        Conjugation::Δῐκειν,
        Conjugation::Ὑπονοεω,
        Conjugation::Διπλᾰσῐοομαι,
        Conjugation::Ἐξικνεομαι,
        Conjugation::Καταπετροω,
        Conjugation::Λαλαχευομαι,
        Conjugation::Μικρογρᾰφεω,
        Conjugation::Λῐνοστᾰτεω,
        Conjugation::Ἀδησᾰ,
        Conjugation::Ἰχᾰνᾰω,
        Conjugation::Μᾰστῐγοω,
        Conjugation::Βᾰρβᾰροομαι,
        Conjugation::Ᾰχρονῐζομαι,
        Conjugation::Εκῑᾰθον,
        Conjugation::Ῐστᾰμαι,
        Conjugation::Ᾰκλαω,
        Conjugation::Ιστεω,
        Conjugation::Εισκᾰτοικεω,
        Conjugation::Ᾰβοαω,
        Conjugation::Ισκεπτομαι,
        Conjugation::Δειδῐᾰ,
        Conjugation::Λανθανομαι,
        Conjugation::Τρᾰπω,
        Conjugation::Ασκηνοω,
        Conjugation::Ᾰποκρῑνομαι,
        Conjugation::Ιμιμνησκομαι,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 226] = [
    // Ποιεω: 206 words (φοβεω, βλασφημεω, γᾰμεω, μῑσεω, διακονεω, ποιεω).
    conjugation!("ποιεω", 206, "~εω";
    stem lemma: "~- like ποιεω";
    stem imperfect: "~- like ποιεω";
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem pass_: "~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ησ- like ποιεω";
    stem pass: "~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ημ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~η- like ποιεω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    infinitive_perf: _, _, derived;
    ),
    // Μελλω: 184 words (θελω, τῠγχᾰνω, δῐδᾰσκω, πῑνω, εὑρῐσκω, κᾰθαιρω). Like Ποιεω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("μελλω", 184, "~ω", like Ποιεω;
    stem lemma: "~- like ἐχω";
    stem imperfect: "~- like ἐχω";
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ημ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_act_2: _, _, derived;
    opt_act_3: _, _, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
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
    // Βουλευω: 125 words (θερᾰπευω, ψῡχω, ἀρχω, νηστευω, βρεχω, κρῑνω). Like Μελλω, except in 61 cells: ind_mid_2 sg, subj_act_2 du, subj_act_3 du, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, ….
    conjugation!("βουλευω", 125, "~ω", like Μελλω;
    stem imperfect: "~- like βουλευω";
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pass_: "~θησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~θητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~σ- like ποιεω";
    stem pass: "~θ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~μ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~- like βουλευω";
    stem pluperfect_act: "~κειν- like ποιεω";
    stem pluperfect: "~- like ποιεω";
    ind_mid_2: "~ῃ|~ει", _, _;
    subj_act_2: _, "~ητον", _;
    subj_act_3: _, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, _;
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
    // Ἀξῐοω: 87 words (ὁμοιοω, μορφοω, ἱδροω, ζηλοω, ναρκοω, κοινοω). Like Βουλευω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("ἀξῐοω", 87, "~οω", like Βουλευω;
    stem lemma: "~- like γῡροω";
    stem imperfect: "~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ωσ- like ποιεω";
    stem pass_: "~ωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ωσ- like ποιεω";
    stem pass: "~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ωκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ωμ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ω- like βουλευω";
    stem pluperfect_act: "~ωκειν- like ποιεω";
    stem pluperfect: "~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Λεγομαι: 71 words (ἐρχομαι, γεινομαι, γῐγνομαι, δεχομαι, δερκομαι, μᾰντευομαι). Like Βουλευω, except in 100 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("λεγομαι", 71, "~ομαι", like Βουλευω;
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~σ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~μ- like ἐχω";
    ind_act_1: "~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_2: "~ῃ", _, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, derived, _;
    subj_act_3: derived, _, derived;
    subj_mid_2: "~ῃ", _, _;
    subj_pass_2: "~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Χρημᾰτῐζω: 70 words (κᾰθᾰρῐζω, ψηφῐζω, κᾰπνῐζω, φενᾱκῐζω, γεμῐζω, σῐζω). Like Βουλευω, except in 50 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("χρημᾰτῐζω", 70, "~ζω", like Βουλευω;
    stem lemma: "~ζ- like χρημᾰτῐζω";
    stem imperfect: "~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~- like χρημᾰτῐζω";
    stem pass_: "~σθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~σμ- like ποιεω";
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~δᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Σκοπεω: 52 words (ἀγᾰθοποιεω, εὐχᾰρῐστεω, ἀγνοεω, ἑτεροζῠγεω, οἰκεω, ὑλακτεω). Like Ποιεω, except in 50 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, perfect_ind_pass_3 pl, ….
    conjugation!("σκοπεω", 52, "~εω", like Ποιεω;
    stem perfect_ind_act_1_sg: "~ηκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~ημ- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~η- like σκοπεω";
    stem pluperfect_act: "~ηκ- like σκοπεω";
    stem pluperfect: "~η- like σκοπεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Φοιτᾰω: 47 words (ἀγᾰπᾰω, γεννᾰω, κῠβερνᾰω, σῑγᾰω, κᾰκκᾰω, μᾰδᾰω). Like Μελλω, except in 28 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φοιτᾰω", 47, "~ᾰω", like Μελλω;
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
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Δῐκᾰζω: 41 words (πυρρᾰζω, βᾰπτῐζω, δᾰμαζω, ἁρμοζω, γογγῠζω, δοκιμᾰζω). Like Χρημᾰτῐζω, except in 78 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δῐκᾰζω", 41, "~ζω", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like ἐχω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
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
    // Τᾰσσω: 36 words (ἀμᾰρῠσσω, ἀϊσσω, πλησσω, τᾰσσω, μᾰσσω, φῠλᾰσσω). Like Βουλευω, except in 67 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("τᾰσσω", 36, "~σσω", like Βουλευω;
    stem lemma: "~σσ- like χρημᾰτῐζω";
    stem imperfect: "~σσ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem pass_: "~χθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~χθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~χθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~γμ- like ἐχω";
    stem pluperfect_act: "~χειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~χθον", _;
    perfect_ind_mid_3: "%ε~κται", _, "%ε~γᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ξαι", _, "%ε~χθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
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
    ),
    // Πειρᾰζω: 34 words (ὀνομᾰζω, σχεδῐᾰζω, πᾰρουσῐᾰζω, κτῐζω, πλεονᾰζω, γυμνᾰζω). Like Χρημᾰτῐζω, except in 7 cells: future_ind_act_3 du, future_ind_mid_3 du, pluperfect_mid_2 sg, pluperfect_pass_1 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, ….
    conjugation!("πειρᾰζω", 34, "~ζω", like Χρημᾰτῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like πειρᾰζω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    pluperfect_mid_2: "ἐ~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ληγω: 30 words (ἀγω, λεγω, τρωγω, φλεγω, ἀμελγω, φωγω). Like Τᾰσσω, except in 51 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ληγω", 30, "~γω", like Τᾰσσω;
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
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    ),
    // Ψηφῐζω: 29 words (γνωρῐζω, ὁρῐζω, ἀρχαϊζω, ἐγγῐζω, ἐλπῐζω, ἁγῐζω). Like Χρημᾰτῐζω, except in 35 cells: perfect_ind_mid_2 du, perfect_ind_mid_3 sg, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, perfect_ind_pass_2 sg, perfect_ind_pass_2 pl, ….
    conjugation!("ψηφῐζω", 29, "~ζω", like Χρημᾰτῐζω;
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~σμ- like σκοπεω";
    stem pluperfect_act: "~κ- like σκοπεω";
    stem pluperfect: "~- like πειρᾰζω";
    perfect_ind_mid_2: _, "ἐ~σθον", _;
    perfect_ind_mid_3: "ἐ~σται", _, "ἐ~δᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~σαι", _, "ἐ~σθε";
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
    pluperfect_mid_2: "ἐ~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ἐ~σθαι", _;
    ),
    // Στᾰζω: 24 words (βᾰζω, ἐλελῐζω, εὐᾱζω, κρᾱζω, στῐζω, σφυζω). Like Ληγω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("στᾰζω", 24, "~ζω", like Ληγω;
    stem lemma: "~ζ- like ἐχω";
    stem imperfect: "~ζ- like ἐχω";
    stem perfect_ind_act_1_sg: "~χ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~γμ- like στηρῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_2: _, "ἐ~χθον", _;
    perfect_ind_mid_3: "ἐ~κται", _, "ἐ~γᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~ξαι", _, "ἐ~χθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἐ~ξο", _, "ἐ~χθε";
    perfect_imperative_mid_3: _, _, "ἐ~χθων";
    perfect_imperative_pass_2: _, _, "ἐ~χθε";
    perfect_imperative_pass_3: "ἐ~χθω", "ἐ~χθων", "ἐ~χθων";
    infinitive_perf: _, "ἐ~χθαι", _;
    ),
    // Ποικιλλω: 23 words (ὑω, εὑω, ἐλπω, ἐρδω, περικλειω, ἑλκῠω). Like Βουλευω, except in 78 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("ποικιλλω", 23, "~ω", like Βουλευω;
    stem lemma: "~- like ἐχω";
    stem imperfect: "~- like ἐλπω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem pass_: "~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~σ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~σ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    perfect_imperative_act_2: derived, _, derived;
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
    // Ᾰφερω: 23 words (ἀλινω, ᾰλᾰμβᾰνω, ᾰφερω, ᾰστρεφω, ᾰβαινω, ᾰδῐωκω). Like Ληγω, except in 117 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ᾰφερω", 23, "ᾰ~ω", like Ληγω;
    stem future_ind_act_1_sg: "~σ- like ᾰφερω";
    stem aorist_ind_act_1_sg: "~σ- like ᾰφερω";
    stem aorist_subj_act_1_sg: "~σ- like ᾰφερω";
    stem pass: "~θ- like ᾰφερω";
    stem perfect_ind_act_1_sg: "~κ- like ᾰφερω";
    stem perfect_ind_mid_1_sg: "~μ- like ᾰφερω";
    ind_act_1: "ἀ~ω", _, "ἀ~ομεν";
    ind_act_2: "ἀ~εις", "ἀ~ετον", _;
    ind_act_3: "ἀ~ει", _, "ἀ~ουσῐ";
    ind_mid_1: "ἀ~ομαι", _, "ἀ~ομεθᾰ";
    ind_mid_2: "ἀ~ῃ", _, _;
    ind_mid_3: _, "ἀ~εσθον", _;
    ind_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    ind_pass_3: "ἀ~εται", "ἀ~εσθον", "ἀ~ονται";
    subj_act_1: "ἀ~ω", _, "ἀ~ωμεν";
    subj_act_2: "ἀ~ῃς", _, _;
    subj_act_3: "ἀ~ῃ", "ἀ~ητον", "ἀ~ωσῐ";
    subj_mid_2: _, "ἀ~ησθον", _;
    subj_mid_3: _, _, "ἀ~ωνται";
    subj_pass_1: "ἀ~ωμαι", _, "ἀ~ωμεθᾰ";
    subj_pass_2: _, _, "ἀ~ησθε";
    subj_pass_3: "ἀ~ηται", _, _;
    opt_act_1: "ἀ~οιμῐ", _, "ἀ~οιμεν";
    opt_act_2: "ἀ~οις", "ἀ~οιτον", _;
    opt_act_3: "ἀ~οι", "ἀ~οιτην", _;
    opt_mid_1: "ἀ~οιμην", _, "ἀ~οιμεθᾰ";
    opt_mid_2: "ἀ~οιο", "ἀ~οισθον", _;
    opt_mid_3: "ἀ~οιτο", "ἀ~οισθην", "ἀ~οιντο";
    opt_pass_2: _, _, "ἀ~οισθε";
    present_imperative_act_2: "ἀ~ε", _, "ἀ~ετε";
    present_imperative_act_3: _, _, "ἀ~οντων";
    present_imperative_mid_2: "ἀ~ου", "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_mid_3: _, _, "ἀ~εσθων";
    present_imperative_pass_2: _, "ἀ~εσθον", "ἀ~εσθε";
    present_imperative_pass_3: "ἀ~εσθω", "ἀ~εσθων", "ἀ~εσθων";
    imperfect_act_1: "η~ον", _, _;
    imperfect_act_2: "η~ες", "η~ετον", "η~ετε";
    imperfect_act_3: "η~ε", _, "η~ον";
    imperfect_mid_1: "η~ομην", _, "η~ομεθᾰ";
    imperfect_mid_2: "η~ου", _, _;
    imperfect_mid_3: "η~ετο", _, "η~οντο";
    imperfect_pass_2: _, "η~εσθον", "η~εσθε";
    imperfect_pass_3: _, "η~εσθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἀ~θησομαι", _, _;
    future_ind_pass_3: _, "ἀ~θησεσθον", _;
    aorist_ind_pass_2: _, "η~θητον", _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "η~σθον", _;
    perfect_ind_mid_3: "η~ται", _, "η~νται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "η~σαι", _, "η~σθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "η~σο", _, "η~σθε";
    perfect_imperative_mid_3: _, _, "η~σθων";
    perfect_imperative_pass_2: _, _, "η~σθε";
    perfect_imperative_pass_3: "η~σθω", "η~σθων", "η~σθων";
    pluperfect_act_1: "η~κειν", _, _;
    pluperfect_mid_1: "η~μην", _, _;
    pluperfect_mid_2: "η~σο", "η~σθον", _;
    pluperfect_mid_3: "η~το", _, "η~ντο";
    pluperfect_pass_1: _, _, "η~μεθᾰ";
    pluperfect_pass_2: _, _, "η~σθε";
    pluperfect_pass_3: _, "η~σθην", _;
    infinitive_pres: "ἀ~ειν", _, "ἀ~εσθαι";
    infinitive_perf: _, "η~σθαι", _;
    participle_pres: "ἀ~ων", _, "ἀ~ομενος";
    ),
    // Δαμνημῐ: 19 words (ἱστημῐ, ἱημῐ, τῐθημῐ, δαμνημῐ, πῐμπλημῐ, φημῐ). Like Λεγομαι, except in 135 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("δαμνημῐ", 19, "~ημῐ", like Λεγομαι;
    ind_act_1: "~ημῐ", _, "~ᾰμεν";
    ind_act_2: "~ης", "~ᾰτον", _;
    ind_act_3: "~ησῐ", _, "~ᾱσῐ";
    ind_mid_1: "~ᾰμαι", _, "~ᾰμεθᾰ";
    ind_mid_2: "~ᾰσαι", _, _;
    ind_mid_3: _, "~ᾰσθον", _;
    ind_pass_2: _, "~ᾰσθον", "~ᾰσθε";
    ind_pass_3: "~ᾰται", "~ᾰσθον", "~ᾰνται";
    subj_act_1: "~ω", _, "~ωμεν";
    subj_act_2: "~ῃς", _, _;
    subj_act_3: "~ῃ", "~ητον", "~ωσῐ";
    subj_mid_2: derived, _, _;
    subj_pass_2: derived, _, _;
    opt_act_1: "~αιην", _, "~αιμεν";
    opt_act_2: "~αιης", "~αιτον", _;
    opt_act_3: "~αιη", "~αιτην", _;
    opt_mid_1: "~αιμην", _, "~αιμεθᾰ";
    opt_mid_2: "~αιο", "~αισθον", _;
    opt_mid_3: "~αιτο", "~αισθην", "~αιντο";
    opt_pass_2: _, _, "~αισθε";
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
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_mid_1: derived, _, derived;
    future_opt_mid_2: derived, derived, derived;
    future_opt_mid_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: derived, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_1: _, _, derived;
    perfect_ind_mid_2: _, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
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
    infinitive_pres: "~ᾰναι", _, "~ᾰσθαι";
    infinitive_perf: _, derived, _;
    participle_pres: "~ᾱς", _, "~ᾰμενος";
    participle_aor: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Νῑκαω: 19 words (νῑκαω, λικμαω, ὀργαω, κρεμαω, κομαω, νωμαω). Like Φοιτᾰω, except in 29 cells: future_ind_mid_2 sg, pluperfect_act_1 sg, pluperfect_mid_1 sg, pluperfect_mid_2 sg, pluperfect_mid_2 du, pluperfect_mid_3 sg, ….
    conjugation!("νῑκαω", 19, "~αω", like Φοιτᾰω;
    stem pass: "~ηθ- like ποιεω";
    future_ind_mid_2: "~ησῃ", _, _;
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
    // Ὀρχεομαι: 18 words (ὀρχεομαι, ἀρνεομαι, ἱκνεομαι, νεομαι, ἀφῐκνεομαι, αἰδεομαι). Like Ποιεω, except in 104 cells: ind_act_3 pl, ind_pass_2 sg, subj_act_3 pl, opt_act_1 sg, opt_act_1 pl, opt_act_2 sg, ….
    conjugation!("ὀρχεομαι", 18, "~εομαι", like Ποιεω;
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ἑπομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ημ- like ἐχω";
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
    future_ind_pass_2: derived, _, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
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
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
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
    // Πεμπω: 17 words (λᾰμπω, βλεπω, ἐρειπω, λειπω, ἑρπω, πεμπω).
    conjugation!("πεμπω", 17, "~~πω";
    stem lemma: "~~π- like βᾰπτῐζω";
    stem imperfect: "~~π- like ἐχω";
    stem future_ind_act_1_sg: "~~ψ- like ἐχω";
    stem pass_: "~~φθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~~φθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~~ψ- like ἐχω";
    stem pass: "~~φθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~πο~φ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~μ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~~- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_mid_1: "ἐ%ε~~μην", _, _;
    pluperfect_mid_2: _, "ἐ%ε~~φθον", _;
    pluperfect_mid_3: "ἐ%ε~~πτο", _, "ἐ%ε~~πᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~~μεθᾰ";
    pluperfect_pass_2: derived, _, "ἐ%ε~~φθε";
    pluperfect_pass_3: _, "ἐ%ε~~φθην", _;
    infinitive_perf: _, _, derived;
    ),
    // Πρεσβευω: 16 words (παυω, δρᾱω, ξῡω, ἰαυω, κλειω, κρουω). Like Βουλευω, except in 37 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("πρεσβευω", 16, "~ω", like Βουλευω;
    stem lemma: "~- like χρημᾰτῐζω";
    stem pass_: "~σθησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~μ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    ),
    // Χᾰλεπτω: 15 words (κρῠπτω, κᾰμπτω, ἁπτω, κῠπτω, θᾰπτω, ἰᾰπτω). Like Λεγομαι, except in 43 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("χᾰλεπτω", 15, "~πτω", like Λεγομαι;
    stem lemma: "~πτ- like βᾰπτῐζω";
    stem imperfect: "~πτ- like ἐχω";
    stem future_ind_act_1_sg: "~ψ- like ἐχω";
    stem pass_: "~φθησ- like ἐχω";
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
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Θωᾰω: 15 words (πεπτω, τᾰττω, ϝερρω, φᾱρω, θωαδδω, θωαιω). Like Δαμνημῐ, except in 53 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("θωᾰω", 15, "~ω", like Δαμνημῐ;
    stem imperfect: "~- like ἐχω";
    ind_act_1: "~ω", _, "~ομεν";
    ind_act_2: "~εις", "~ετον", _;
    ind_act_3: "~ει", _, "~ουσῐ|~ουσῐν";
    ind_mid_1: "~ομαι", _, "~ομεθᾰ";
    ind_mid_2: "~εαι", _, _;
    ind_mid_3: _, "~εσθον", _;
    ind_pass_2: _, "~εσθον", "~εσθε";
    ind_pass_3: "~εται", "~εσθον", "~ονται";
    subj_act_3: _, _, "~ωσῐ|~ωσῐν";
    subj_mid_2: "~ηαι", _, _;
    subj_pass_2: "~ηαι", _, _;
    opt_act_1: "~οιμῐ", _, "~οιμεν";
    opt_act_2: "~οις", "~οιτον", _;
    opt_act_3: "~οι", "~οιτην", _;
    opt_mid_1: "~οιμην", _, "~οιμεθᾰ";
    opt_mid_2: "~οιο", "~οισθον", _;
    opt_mid_3: "~οιτο", "~οισθην", "~οιντο";
    opt_pass_2: _, _, "~οισθε";
    present_imperative_act_2: "~ε", _, "~ετε";
    present_imperative_act_3: _, _, "~οντων";
    present_imperative_mid_2: "~εο", "~εσθον", "~εσθε";
    present_imperative_mid_3: _, _, "~εσθων";
    present_imperative_pass_2: _, "~εσθον", "~εσθε";
    present_imperative_pass_3: "~εσθω", "~εσθων", "~εσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    infinitive_pres: "~ειν", _, "~εσθαι";
    participle_pres: "~ων", _, "~ομενος";
    ),
    // Πῠρσαινω: 15 words (ἐοικᾰ, κειμαι, δυναμαι, οἰδᾰ, δει, ἐτλην). Like Θωᾰω, except in 19 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πῠρσαινω", 15, "~", like Θωᾰω;
    stem lemma: "~- like βᾰπτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Σειω: 15 words (ἀκουω, ζεω, σειω, δεικνῠω, κελευω, παιω). Like Πρεσβευω, except in 22 cells: perfect_ind_mid_3 sg, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, perfect_subj_mid_3 du, perfect_subj_pass_1 pl, perfect_subj_pass_2 sg, ….
    conjugation!("σειω", 15, "~ω", like Πρεσβευω;
    stem perfect_ind_act_1_sg: "~κ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~σμ- like βουλευω";
    stem pluperfect: "~σ- like σειω";
    perfect_ind_mid_3: "%ε~σται", _, "%ε~σᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ρρεω: 14 words (πνεω, ῥεω, θεω, πλεω, χεω, ἐκχεω). Like Πῠρσαινω, except in 60 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_3 du, ind_pass_2 du, ind_pass_2 pl, ….
    conjugation!("ρρεω", 14, "~ω", like Πῠρσαινω;
    stem future_ind_act_1_sg: "~υσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~υσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~υσ- like χεω";
    stem pass: "~υσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~υκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~υσμ- like ἐχω";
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
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Μηκᾰομαι: 14 words (μναομαι, καυχᾰομαι, ἀραομαι, χρᾰομαι, μᾰσαομαι, ἀλαομαι). Like Ὀρχεομαι, except in 94 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μηκᾰομαι", 14, "~αομαι", like Ὀρχεομαι;
    stem pass_: "~ησ- like ἐχω";
    ind_act_1: "~αομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: "~ωμαι", _, "~ωμεθᾰ";
    ind_mid_2: "~ᾳ", "~ᾱσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: derived, derived, "~ᾱσθε";
    ind_pass_3: "~ᾱται", derived, "~ωνται";
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~ᾳ", "~ᾱσθον", _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~ᾳ", _, "~ᾱσθε";
    subj_pass_3: "~ᾱται", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: "~ῳμην", _, "~ῳμεθᾰ";
    opt_mid_2: "~ῳο", "~ῳσθον", _;
    opt_mid_3: "~ῳτο", "~ῳσθην", "~ῳντο";
    opt_pass_2: _, _, "~ῳσθε";
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: "~ω", derived, "~ᾱσθε";
    present_imperative_mid_3: _, _, "~ᾱσθων";
    present_imperative_pass_2: _, derived, "~ᾱσθε";
    present_imperative_pass_3: "~ᾱσθω", "~ᾱσθων", "~ᾱσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: "ἐ~ωμην", _, "ἐ~ωμεθᾰ";
    imperfect_mid_2: "ἐ~ω", "ἐ~ᾱσθον", _;
    imperfect_mid_3: "ἐ~ᾱτο", _, "ἐ~ωντο";
    imperfect_pass_2: _, derived, "ἐ~ᾱσθε";
    imperfect_pass_3: _, "ἐ~ᾱσθην", _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    infinitive_pres: derived, _, "~ᾱσθαι";
    participle_pres: derived, _, "~ωμενος";
    ),
    // Δῐωκω: 14 words (βρῡκω, πεκω, πλεκω, τηκω, ἱληκω, δῐωκω). Like Τᾰσσω, except in 37 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δῐωκω", 14, "~κω", like Τᾰσσω;
    stem lemma: "~κ- like βᾰπτῐζω";
    stem imperfect: "~κ- like ἐχω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ξ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_3: _, _, "%ε~χᾰται";
    pluperfect_mid_3: _, _, "ἐ%ε~χᾰτο";
    ),
    // Λογῐζομαι: 13 words (λογῐζομαι, χᾰρῐζομαι, ἁζομαι, λῐᾰζομαι, πλειστηρῐζομαι, ληϊζομαι). Like Χρημᾰτῐζω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λογῐζομαι", 13, "~ζομαι", like Χρημᾰτῐζω;
    stem lemma: "~ζ- like βᾰπτῐζω";
    stem imperfect: "~ζ- like ἐχω";
    stem future_ind_act_1_sg: "~- like φαινω";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_subj_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like ἐχω";
    stem pluperfect_act: "~κειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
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
    ),
    // Εὐλογεω: 13 words (εὐδοκεω, ὀλιγαρχεω, μοναρχεω, χραισμεω, οἰκοφθορεω, ὁμᾰδεω). Like Σκοπεω, except in 46 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_pass_2 sg, ….
    conjugation!("εὐλογεω", 13, "~εω", like Σκοπεω;
    stem imperfect: "~- like εὐλογεω";
    stem aorist_ind_act_1_sg: "~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ἐλπω";
    stem perfect_ind_act_1_sg: "~ηκ- like πεμπω";
    stem perfect_ind_mid_2_sg: "~η- like εὐλογεω";
    stem pluperfect: "~η- like εὐλογεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_2: derived, _, _;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_1: _, _, "~ημεθᾰ";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: "~ημαι", _, _;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "~ημενος";
    ),
    // Πορσῡνω: 13 words (πληθῡνω, ἀμῡνω, ἰθῡνω, αἰσχῡνω, πλῡνω, μολῡνω). Like Ληγω, except in 66 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πορσῡνω", 13, "~ῡνω", like Ληγω;
    stem lemma: "~ῡν- like χρημᾰτῐζω";
    stem imperfect: "~ῡν- like βουλευω";
    stem future_ind_act_1_sg: "~ῠν- like χρημᾰτῐζω";
    stem pass_: "~ῠνθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῡν- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῡνθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡν- like ἐχω";
    stem pass: "~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῠγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠσμ- like ἐχω";
    stem pluperfect_act: "~ῠγκειν- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~ῠνθον", _;
    perfect_ind_mid_3: "%ε~ῠνται", _, "%ε~ῠνᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ῠνσαι", _, "%ε~ῠνθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ῠνσο", _, "%ε~ῠνθε";
    perfect_imperative_mid_3: _, _, "%ε~ῠνθων";
    perfect_imperative_pass_2: _, _, "%ε~ῠνθε";
    perfect_imperative_pass_3: "%ε~ῠνθω", "%ε~ῠνθων", "%ε~ῠνθων";
    pluperfect_mid_1: "ἐ%ε~ῠσμην", _, _;
    pluperfect_mid_2: "ἐ%ε~ῠνσο", "ἐ%ε~ῠνθον", _;
    pluperfect_mid_3: "ἐ%ε~ῠντο", _, "ἐ%ε~ῠνᾰτο";
    pluperfect_pass_1: _, _, "ἐ%ε~ῠσμεθᾰ";
    pluperfect_pass_2: _, _, "ἐ%ε~ῠνθε";
    pluperfect_pass_3: _, "ἐ%ε~ῠνθην", _;
    infinitive_perf: _, "%ε~ῠνθαι", _;
    ),
    // Σημαινω: 13 words (σημαινω, φαινω, ῥαινω, ὑφαινω, ὁρμαινω, χᾰλεπαινω). Like Ληγω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σημαινω", 13, "~αινω", like Ληγω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem imperfect: "~αιν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰν- like φαινω";
    stem pass_: "~ανθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ην- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ανθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ην- like ἐχω";
    stem pass: "~ανθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~αγκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾰσμ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ᾰν- like φαινω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Σκᾰνδᾰλῐζω: 12 words (σκᾰνδᾰλῐζω, δειγμᾰτῐζω, βλυζω, βᾰστᾰζω, λεσβιαζω, σιφνιαζω). Like Βουλευω with `ˇ` after each pattern, except in 55 cells: subj_act_2 du, subj_act_3 du, perfect_ind_act_1 pl, perfect_ind_act_2 sg, perfect_ind_act_2 du, perfect_ind_act_2 pl, ….
    conjugation!("σκᾰνδᾰλῐζω", 12, "~ωˇ", like Βουλευω with "ˇ";
    subj_act_2: _, derived, _;
    subj_act_3: _, "~ητονˇ", _;
    perfect_ind_act_1: _, _, "%ε~κᾰμενˇ";
    perfect_ind_act_2: "%ε~κᾰςˇ", "%ε~κᾰτονˇ", "%ε~κᾰτεˇ";
    perfect_ind_act_3: "%ε~κεˇ", derived, "%ε~κᾱσῐˇ";
    perfect_ind_mid_1: "%ε~μαιˇ", _, _;
    perfect_ind_mid_2: "%ε~σαιˇ", _, "%ε~σθεˇ";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
    perfect_subj_act_1: "%ε~κωˇ", _, "%ε~κωμενˇ";
    perfect_subj_act_2: "%ε~κῃςˇ", "%ε~κητονˇ", "%ε~κητεˇ";
    perfect_subj_act_3: "%ε~κῃˇ", derived, "%ε~κωσῐˇ";
    perfect_subj_mid_1: "%ε~μένος ὦˇ", _, _;
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: "%ε~κοιμῐˇ", _, _;
    perfect_imperative_act_2: derived, "%ε~κετονˇ", _;
    perfect_imperative_act_3: "%ε~κετωˇ", "%ε~κετωνˇ", _;
    perfect_imperative_mid_2: _, _, derived;
    perfect_imperative_mid_3: "%ε~σθωˇ", "%ε~σθωνˇ", derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_act_1: _, _, "ἐ%ε~κεμενˇ";
    pluperfect_act_2: "ἐ%ε~κειςˇ", "ἐ%ε~κετονˇ", "ἐ%ε~κετεˇ";
    pluperfect_act_3: "ἐ%ε~κειˇ", "ἐ%ε~κετηνˇ", "ἐ%ε~κεσᾰνˇ";
    pluperfect_mid_1: _, _, "ἐ%ε~μεθᾰˇ";
    pluperfect_mid_2: _, _, "ἐ%ε~σθεˇ";
    pluperfect_mid_3: _, "ἐ%ε~σθηνˇ", _;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: "%ε~κεναιˇ", _, _;
    participle_perf: "%ε~κωςˇ", "%ε~μενοςˇ", derived;
    ),
    // Ζευγνῡμῐ: 12 words (ῥηγνῡμῐ, πηγνῡμῐ, μῑγνῡμῐ, ζευγνῡμῐ, οἰγνῡμῐ, ὀμοργνῡμῐ). Like Ληγω, except in 24 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζευγνῡμῐ", 12, "~γνῡμῐ", like Ληγω;
    stem lemma: "~γν- like σβεννῡμῐ";
    stem imperfect: "~γν- like σβεννῡμῐ";
    stem perfect_ind_act_1_sg: "~χ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    ),
    // Ζωννῡμῐ: 12 words (ῥωννῡμῐ, ἑννῡμῐ, πετᾰννῡμῐ, σβεννῡμῐ, κερᾰννῡμῐ, ζωννῡμῐ). Like Ποικιλλω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ζωννῡμῐ", 12, "~ννῡμῐ", like Ποικιλλω;
    stem lemma: "~νν- like σβεννῡμῐ";
    stem imperfect: "~νν- like σβεννῡμῐ";
    stem aorist_ind_act_1_sg: "~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem perfect_ind_mid_1_sg: "~μ- like στηρῐζω";
    stem perfect_ind_mid_2_sg: "~- like σκοπεω";
    stem pluperfect: "~- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Σῑνομαι: 12 words (ἑζομαι, πετομαι, βουλομαι, οἰομαι, οἰχομαι, ἐρομαι). Like Πῠρσαινω, except in 58 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_3 du, ….
    conjugation!("σῑνομαι", 12, "~ομαι", like Πῠρσαινω;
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
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, derived;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Αἰθω: 12 words (πειθω, αἰθω, περθω, ληθω, κλωθω, κευθω). Like Σειω, except in 69 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("αἰθω", 12, "~θω", like Σειω;
    stem lemma: "~θ- like ἐχω";
    stem imperfect: "~θ- like ἐχω";
    stem future_ind_act_1_sg: "~σ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: derived, derived, derived;
    perfect_ind_mid_3: _, _, "%ε~θᾰται";
    perfect_ind_pass_1: _, _, derived;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    ),
    // Βᾰδιζω: 12 words (εὐαγγελιζω, βᾰδιζω, στρᾰβιζω, καθιζω, στιγματιζω, βαλλιζω). Like Πεμπω, except in 83 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βᾰδιζω", 12, "~~ζω", like Πεμπω;
    stem lemma: "~~ζ- like χρημᾰτῐζω";
    stem imperfect: "~~ζ- like βουλευω";
    stem future_ind_act_1_sg: "~~- like χρημᾰτῐζω";
    stem pass_: "~~σθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~σθητον- like ποιεω";
    stem pass: "~~σθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~κ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~σμ- like ἐχω";
    stem pluperfect_act: "~~κειν- like ποιεω";
    stem pluperfect: "~~σ- like σειω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~~σω", _, _;
    aorist_subj_act_2: _, _, "~~σητε";
    aorist_subj_act_3: "~~σῃ", "~~σητον", "~~σωσῐ|~~σωσῐν";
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
    perfect_ind_mid_2: _, "%ε~~σθον", _;
    perfect_ind_mid_3: "%ε~~σται", _, "%ε~~σᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~~σαι", _, "%ε~~σθε";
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
    pluperfect_mid_2: "ἐ%ε~~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑσα~", _, _;
    infinitive_perf: _, "%ε~ῑσθα~", _;
    participle_aor: "~~σᾱς", "~~σᾰμενος", _;
    ),
    // Λῡω: 11 words (λῡω, δῡω, βλῡω, καμμῡω, καταμῡω, κᾰσσῡω). Like Μελλω, except in 82 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λῡω", 11, "~ῡω", like Μελλω;
    stem lemma: "~ῡ- like χρημᾰτῐζω";
    stem imperfect: "~ῡ- like βουλευω";
    stem future_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem pass_: "~ῠθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῠθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡσ- like ποιεω";
    stem pass: "~ῠθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῠμ- like ποιεω";
    stem pluperfect_act: "~ῠκειν- like ποιεω";
    stem pluperfect: "~ῠ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~ῠσθον", _;
    perfect_ind_mid_3: "%ε~ῠται", _, "%ε~ῠνται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ῠσαι", _, "%ε~ῠσθε";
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
    pluperfect_mid_2: "ἐ%ε~ῠσο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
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
    // Ὁμᾰρτεω: 10 words (πωλεω, αἱρεω, ἀγραυλεω, αἰνεω, βῑνεω, ὑμνεω). Like Μελλω, except in 24 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ὁμᾰρτεω", 10, "~εω", like Μελλω;
    stem lemma: "~ε- like βᾰπτῐζω";
    stem imperfect: "~ε- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    ),
    // Σοφῐζω: 10 words (σοφῐζω, ἑλληνῐζω, σῳζω, ἀγορᾰζω, ἁγνῐζω, κεᾰζω). Like Χρημᾰτῐζω, except in 5 cells: perfect_ind_mid_3 pl, pluperfect_pass_1 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("σοφῐζω", 10, "~ζω", like Χρημᾰτῐζω;
    stem pluperfect: "~σ- like σειω";
    perfect_ind_mid_3: _, _, "%ε~σᾰται";
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Σπευδω: 10 words (ᾀδω, ἀειδω, μεδω, δῐδω, σπευδω, ψευδω). Like Ζωννῡμῐ, except in 47 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σπευδω", 10, "~δω", like Ζωννῡμῐ;
    stem lemma: "~δ- like βᾰπτῐζω";
    stem imperfect: "~δ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like στηρῐζω";
    stem pluperfect: "~- like πειρᾰζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: "ἐ~σται", _, "ἐ~δᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Μνημονευω: 9 words (στεφω, ἀροω, μνημονευω, σοφιστευω, στρᾰτευω, δηϊοω). Like Βουλευω, except in 52 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("μνημονευω", 9, "~ω", like Βουλευω;
    stem lemma: "~- like χρημᾰτῐζω";
    stem pass_: "~θησ- like ποιεω";
    stem pass: "~θ- like ποιεω";
    stem perfect_ind_act_1_sg: "~κ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~μ- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~- like σκοπεω";
    stem pluperfect: "~- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Χραω: 9 words (γλᾰγᾰω, χραω, σκῐαω, τρῠγᾰω, πασχητῐαω, κνᾰω). Like Νῑκαω, except in 22 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_pass_3 pl, aorist_opt_pass_1 pl, aorist_opt_pass_2 du, aorist_opt_pass_2 pl, ….
    conjugation!("χραω", 9, "~αω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem pass_: "~ησθησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ησθητον- like ποιεω";
    stem pass: "~ησθ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~η- like βουλευω";
    stem pluperfect_act: "~ηκειν- like ποιεω";
    stem pluperfect: "~η- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Βδᾰλλω: 9 words (θᾰλλω, πᾰλλω, βδᾰλλω, ψᾰλλω, ἰᾰλλω, δαιδᾰλλω). Like Πεμπω, except in 109 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βδᾰλλω", 9, "~ᾰ~λω", like Πεμπω;
    stem lemma: "~ᾰ~λ- like χρημᾰτῐζω";
    stem imperfect: "~ᾰ~λ- like βουλευω";
    stem aorist_ind_act_1_sg: "~η~- like ἐχω";
    stem aorist_ind_pass_1_sg: "~α~ητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~α~- like θᾰλλω";
    stem perfect_ind_mid_1_sg: "~επα~μ- like θᾰλλω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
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
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    future_opt_mid_1: derived, _, derived;
    future_opt_mid_2: derived, derived, derived;
    future_opt_mid_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: _, _, derived;
    perfect_ind_mid_2: _, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_2: "~επα~σαι", "~επα~θον", "~επα~θε";
    perfect_ind_pass_3: "~επα~ται", "~επα~θον", "~επα~ᾰται";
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: "~επα~σο", "~επα~θον", "~επα~θε";
    perfect_imperative_pass_3: "~επα~θω", "~επα~θων", "~επα~θων";
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_fut: derived, _, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Ἐνᾰντῐοομαι: 8 words (στραγγᾰλοομαι, χειροομαι, ἐνᾰντῐοομαι, δεξῐοομαι, λαχνοομαι, λουτροομαι). Like Ἀξῐοω, except in 100 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐνᾰντῐοομαι", 8, "~οομαι", like Ἀξῐοω;
    stem future_ind_act_1_sg: "~ωσ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ωσ- like ἑπομαι";
    ind_act_1: "~οομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_2: _, "~ουσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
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
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: _, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_2: _, "ἐ~ουσθον", _;
    imperfect_pass_2: _, derived, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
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
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    pluperfect_act_1: derived, _, _;
    infinitive_pres: derived, _, _;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Πλᾰσσω: 8 words (πλᾰσσω, πᾰσσω, βρᾰσσω, ἱμᾰσσω, ἐρεσσω, βλῐσσω). Like Λεγομαι, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πλᾰσσω", 8, "~σω", like Λεγομαι;
    stem lemma: "~σ- like χρημᾰτῐζω";
    stem imperfect: "~σ- like ἐχω";
    stem future_ind_act_1_sg: "~- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like ἐχω";
    stem aorist_subj_act_1_sg: "~- like ποιεω";
    stem pluperfect: "~- like σειω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~θον", _;
    perfect_ind_mid_3: _, _, "%ε~ᾰται";
    perfect_ind_pass_2: "%ε~αι", _, "%ε~θε";
    perfect_imperative_mid_2: "%ε~ο", _, "%ε~θε";
    perfect_imperative_mid_3: _, _, "%ε~θων";
    perfect_imperative_pass_2: _, _, "%ε~θε";
    perfect_imperative_pass_3: "%ε~θω", "%ε~θων", "%ε~θων";
    pluperfect_mid_2: "ἐ%ε~ο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_mid_1: "%ε~ομαι", _, _;
    future_perfect_ind_mid_3: _, "%ε~εσθον", _;
    future_perfect_ind_pass_1: _, _, "%ε~ομεθᾰ";
    future_perfect_ind_pass_2: "%ε~ῃ", "%ε~εσθον", "%ε~εσθε";
    future_perfect_ind_pass_3: "%ε~εται", "%ε~εσθον", "%ε~ονται";
    future_perfect_opt_pass_1: "%ε~οιμην", _, "%ε~οιμεθᾰ";
    future_perfect_opt_pass_2: "%ε~οιο", "%ε~οισθον", "%ε~οισθε";
    future_perfect_opt_pass_3: "%ε~οιτο", "%ε~οισθην", "%ε~οιντο";
    infinitive_perf: _, "%ε~θαι", _;
    infinitive_futp: _, _, "%ε~εσθαι";
    participle_futp: _, _, "%ε~ομενος";
    ),
    // Ναιρεω: 8 words (ἀναιρεω, ἀφαιρεω, κᾰθαιρεω, ἐξαιρεω, δῐαιρεω, ὑφαιρεω). Like Ληγω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ναιρεω", 8, "~αιρεω", like Ληγω;
    stem lemma: "~αιρ- like ποιεω";
    stem imperfect: "~ῃρ- like εὐλογεω";
    stem future_ind_act_1_sg: "~αιρησ- like ποιεω";
    stem pass_: "~αιρεθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ειλ- like ἀναιρεω";
    stem aorist_ind_pass_1_sg: "~ῃρεθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ελ- like ἀναιρεω";
    stem pass: "~αιρεθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῃρηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ῃρημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ῃρη- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἐπερχομαι: 8 words (προερχομαι, ἀπερχομαι, ἐπερχομαι, κᾰτερχομαι, ἀνερχομαι, ξῠνερχομαι). Like Σῑνομαι, except in 46 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 du, ind_pass_3 du, subj_mid_3 du, ….
    conjugation!("ἐπερχομαι", 8, "~ερχομαι", like Σῑνομαι;
    stem lemma: "~ερχ- like ἐπερχομαι";
    stem imperfect: "~ηρχ- like ἐπερχομαι";
    stem aorist_ind_act_1_sg: "~ηλθ- like ἐπερχομαι";
    stem aorist_subj_act_1_sg: "~ελθ- like ἐπερχομαι";
    stem perfect_ind_act_1_sg: "~εληλῠθ- like πεμπω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: derived, _, _;
    future_ind_mid_2: derived, derived, _;
    future_opt_mid_1: derived, _, derived;
    future_opt_mid_2: derived, derived, derived;
    future_opt_mid_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    participle_aor: _, derived, _;
    ),
    // Ἀνῐστημῐ: 8 words (πᾰρῐστημῐ, ἀνῐστημῐ, ἀπᾰνῐστημῐ, ἐγκᾰθῐστημῐ, δῐϊστημῐ, ἐμπιμπρημι). Like Βδᾰλλω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀνῐστημῐ", 8, "~ῐ~ημῐ", like Βδᾰλλω;
    stem lemma: "~ῐ~- like ἀνῐστημῐ";
    stem imperfect: "~ῑ~- like ἀνῐστημῐ";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass_: "~ᾰ~ᾰθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~ησ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ε~ᾰθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem pass: "~ᾰ~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ε~ᾰκ- like πεμπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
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
    pluperfect_act_1: "~ε~ηκειν", _, _;
    ),
    // Τειρω: 8 words (κειρω, πειρω, ἐγειρω, κτεινω, σπειρω, φθειρω). Like Πεμπω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τειρω", 8, "~ει~ω", like Πεμπω;
    stem lemma: "~ει~- like χρημᾰτῐζω";
    stem imperfect: "~ει~- like βουλευω";
    stem future_ind_act_1_sg: "~ε~- like φαινω";
    stem pass_: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ει~- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ει~- like ποιεω";
    stem pass: "~ᾰ~- like θᾰλλω";
    stem perfect_ind_act_1_sg: "~ᾰ~κ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~μ- like στηρῐζω";
    stem pluperfect: "~ᾰ~- like ἐγειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "ἐ~ᾰ~θον", _;
    perfect_ind_mid_3: "ἐ~ᾰ~ται", _, "ἐ~ᾰ~ᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~ᾰ~σαι", _, "ἐ~ᾰ~θε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἐ~ᾰ~σο", _, "ἐ~ᾰ~θε";
    perfect_imperative_mid_3: _, _, "ἐ~ᾰ~θων";
    perfect_imperative_pass_2: _, _, "ἐ~ᾰ~θε";
    perfect_imperative_pass_3: "ἐ~ᾰ~θω", "ἐ~ᾰ~θων", "ἐ~ᾰ~θων";
    pluperfect_act_1: "ἐ~ᾰ~κειν", _, _;
    pluperfect_mid_2: "ἐ~ᾰ~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ἐ~ᾰ~θαι", _;
    ),
    // Τελλω: 8 words (βᾰλλω, στελλω, ἀγγελλω, προβαλλω, ἀτασθαλλω, τῐλλω). Like Βᾰδιζω, except in 71 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τελλω", 8, "~~λω", like Βᾰδιζω;
    stem lemma: "~~λ- like βᾰπτῐζω";
    stem imperfect: "~~λ- like ἐχω";
    stem future_ind_act_1_sg: "~~- like φαινω";
    stem pass_: "~~θησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ι~- like ἐχω";
    stem aorist_subj_act_1_sg: "~ι~- like ἐχω";
    stem perfect_ind_act_1_sg: "~τα~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~τα~μ- like ἐλπω";
    stem pluperfect: "~τα~- like ἐγειρω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_2: _, "~τα~θον", _;
    perfect_ind_mid_3: "~τα~ται", _, "~τα~ᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "~τα~σαι", _, "~τα~θε";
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
    pluperfect_mid_2: "ἐ~τα~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "~τᾱ~θαι", _;
    ),
    // Νεμω: 8 words (μενω, ἐδω, νεμω, δερω, δεμω, ξῠμμενω). Like Τελλω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("νεμω", 8, "~~ω", like Τελλω;
    stem lemma: "~~- like ἐχω";
    stem imperfect: "~~- like βουλευω";
    stem aorist_ind_act_1_sg: "~ι~- like ποιεω";
    stem aorist_ind_pass_1_sg: "~~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~- like ποιεω";
    stem pass: "~~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~~ημ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~~η- like νῑκαω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ψῑλοω: 7 words (στενοω, ἐλευθεροω, πτεροω, ὑπνοω, κεραυνοω, φορτοω). Like Ἀξῐοω, except in 31 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, perfect_ind_pass_3 pl, ….
    conjugation!("ψῑλοω", 7, "~οω", like Ἀξῐοω;
    stem pass_: "~ωθησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ωκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~ωμ- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~ω- like σκοπεω";
    stem pluperfect_act: "~ωκ- like σκοπεω";
    stem pluperfect: "~ω- like σκοπεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἀλῠω: 7 words (φῠω, ἐνδῠω, κῠω, κωλῠω, ἀλῠω, μηνῠω). Like Λῡω, except in 81 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀλῠω", 7, "~ῠω", like Λῡω;
    stem lemma: "~ῠ- like χρημᾰτῐζω";
    stem imperfect: "~ῠ- like βουλευω";
    stem pass_: "~ῡθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῡσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῡθητον- like ποιεω";
    stem pass: "~ῡθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῡκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῡμ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ῡ- like βουλευω";
    stem pluperfect_act: "~ῡκειν- like ποιεω";
    stem pluperfect: "~ῡ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Εἰρω: 7 words (ἀλεξω, εἰρω, ἀειρω, κλῠω, σευω, πορφῠρω). Like Πῠρσαινω, except in 43 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, aorist_subj_mid_2 sg, ….
    conjugation!("εἰρω", 7, "~ω", like Πῠρσαινω;
    stem imperfect: "~- like ἀειρω";
    stem aorist_ind_act_1_sg: "~- like ἐλπω";
    stem aorist_subj_act_1_sg: "~- like ἐχω";
    stem perfect_ind_act_1_sg: "~κ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~μ- like ἐλπω";
    stem pluperfect: "~- like ἀειρω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "~θον", _;
    perfect_ind_mid_3: "~ται", _, "~ᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "~σαι", _, "~θε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "~σο", _, "~θε";
    perfect_imperative_mid_3: _, _, "~θων";
    perfect_imperative_pass_2: _, _, "~θε";
    perfect_imperative_pass_3: "~θω", "~θων", "~θων";
    pluperfect_act_1: "~κειν", _, _;
    pluperfect_mid_2: "~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "~θαι", _;
    ),
    // Φειδομαι: 7 words (εἰδομαι, ἐλδομαι, μελδομαι, ἡδομαι, μηδομαι, λῐνδομαι). Like Λεγομαι, except in 54 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 du, ind_pass_3 du, subj_mid_3 du, ….
    conjugation!("φειδομαι", 7, "~δομαι", like Λεγομαι;
    stem lemma: "~δ- like ἐπερχομαι";
    stem imperfect: "~δ- like ἐπερχομαι";
    stem future_ind_act_1_sg: "~σ- like φειδομαι";
    stem pass_: "~σθησ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like φειδομαι";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_3: "%ε~σται", _, "%ε~δᾰται";
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: derived, _, _;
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
    // Πληττω: 7 words (φῠλᾰττω, κηρῡττω, πληττω, σᾰττω, ἀλλᾰττω, ὀρῠττω). Like Ληγω, except in 45 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("πληττω", 7, "~ττω", like Ληγω;
    stem lemma: "~ττ- like χρημᾰτῐζω";
    stem imperfect: "~ττ- like βουλευω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem pass_: "~γησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~γητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ξ- like ποιεω";
    stem pass: "~γ- like θᾰλλω";
    stem perfect_ind_act_1_sg: "~γ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~γμ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    ),
    // Εὐφραινω: 6 words (μιαινω, κερδαινω, μελαινω, εὐφραινω, λευκαινω, μωραινω). Like Σημαινω, except in 23 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("εὐφραινω", 6, "~αινω", like Σημαινω;
    stem lemma: "~αιν- like χρημᾰτῐζω";
    stem future_ind_act_1_sg: "~αν- like φαινω";
    stem pass_: "~ανθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾱν- like ἐχω";
    stem aorist_subj_act_1_sg: "~ᾱν- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰγκ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Λοιπογρᾰφεω: 6 words (κᾰταφρονεω, κᾰταργεω, λοιπογρᾰφεω, τερᾰτουργεω, δογμᾰτοποιεω, πᾰθεω). Like Πεμπω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λοιπογρᾰφεω", 6, "~ᾰ~εω", like Πεμπω;
    stem lemma: "~α~- like ποιεω";
    stem imperfect: "~α~- like ποιεω";
    stem future_ind_act_1_sg: "~α~ησ- like ἐχω";
    stem pass_: "~α~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~α~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~α~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~α~ησ- like ἐχω";
    stem pass: "~α~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~α~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~α~ημ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~α~η- like βουλευω";
    stem pluperfect_act: "~α~ηκειν- like ποιεω";
    stem pluperfect: "~α~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Θρῠπτω: 6 words (βᾰπτω, σκηπτω, θρῠπτω, γνᾰμπτω, μᾰρπτω, δρῠπτω). Like Χᾰλεπτω, except in 86 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("θρῠπτω", 6, "~πτω", like Χᾰλεπτω;
    stem lemma: "~πτ- like χρημᾰτῐζω";
    stem imperfect: "~πτ- like βουλευω";
    stem future_ind_act_1_sg: "~ψ- like ποιεω";
    stem pass_: "~φησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ψ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ποιεω";
    stem pass: "~φθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~πτ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~μμ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~φθον", _;
    perfect_ind_mid_3: "%ε~πται", _, "%ε~φᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ψαι", _, "%ε~φθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ψο", _, "%ε~φθε";
    perfect_imperative_mid_3: _, _, "%ε~φθων";
    perfect_imperative_pass_2: _, _, "%ε~φθε";
    perfect_imperative_pass_3: "%ε~φθω", "%ε~φθων", "%ε~φθων";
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
    infinitive_perf: _, "%ε~φθαι", _;
    infinitive_futp: _, _, derived;
    participle_futp: _, _, derived;
    ),
    // Νῑημῐ: 6 words (προϊημῐ, ξῠνῑημῐ, ἐφῑημῐ, κᾰθῑημῐ, ἐνῑημῐ, νῑημῐ). Like Σῑνομαι, except in 122 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("νῑημῐ", 6, "~ῑημῐ", like Σῑνομαι;
    stem future_ind_act_1_sg: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ηκ- like εὐλογεω";
    stem perfect_ind_act_1_sg: "~εικ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ειμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ει- like ἀναιρεω";
    ind_act_1: "~ῑημῐ", _, "~ῑεμεν";
    ind_act_2: "~ῑης", "~ῑετον", _;
    ind_act_3: "~ῑησῐ|~ῑησῐν", _, "~ῑᾱσι|~ῑᾱσιν";
    ind_mid_1: "~ῑεμαι", _, "~ῑεμεθᾰ";
    ind_mid_2: "~ῑεσαι", derived, _;
    ind_mid_3: _, "~ῑεσθον", _;
    ind_pass_2: _, "~ῑεσθον", "~ῑεσθε";
    ind_pass_3: "~ῑεται", "~ῑεσθον", "~ῑενται";
    subj_act_1: "~ῑω", _, "~ῑωμεν";
    subj_act_2: "~ῑῃς", _, _;
    subj_act_3: "~ῑῃ", "~ῑητον", "~ῑωσῐ|~ῑωσῐν";
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, "~ῑησθον", _;
    subj_mid_3: _, _, "~ῑωνται";
    subj_pass_1: "~ῑωμαι", _, "~ῑωμεθᾰ";
    subj_pass_2: derived, _, "~ῑησθε";
    subj_pass_3: "~ῑηται", _, _;
    opt_act_1: "~ῑειην", _, "~ῑειμεν|~ῑειημεν";
    opt_act_2: "~ῑειης", "~ῑειτον|~ῑειητον", "~ῑειτε|~ῑειητε";
    opt_act_3: "~ῑειη", "~ῑειτην|~ῑειητην", "~ῑειεν|~ῑειησᾰν";
    opt_mid_1: "~ῑειμην", _, "~ῑειμεθᾰ|~ῑοιμεθᾰ";
    opt_mid_2: "~ῑειο", "~ῑεισθον|~ῑοισθον", "~ῑεισθε|~ῑοισθε";
    opt_mid_3: "~ῑειτο|~ῑοιτο", "~ῑεισθην|~ῑοισθην", "~ῑειντο|~ῑοιντο";
    opt_pass_2: _, _, derived;
    present_imperative_act_2: "~ῑει", _, "~ῑετε";
    present_imperative_act_3: _, _, "~ῑεντων";
    present_imperative_mid_2: "~ῑεσο|~ῑου", "~ῑεσθον", "~ῑεσθε";
    present_imperative_mid_3: _, _, "~ῑεσθων";
    present_imperative_pass_2: _, "~ῑεσθον", "~ῑεσθε";
    present_imperative_pass_3: "~ῑεσθω", "~ῑεσθων", "~ῑεσθων";
    imperfect_act_1: "~ῑην", _, _;
    imperfect_act_2: "~ῑεις", "~ῑετον", "~ῑετε";
    imperfect_act_3: "~ῑει", _, "~ῑεσᾰν";
    imperfect_mid_1: "~ῑεμην", _, "~ῑεμεθᾰ";
    imperfect_mid_2: "~ῑεσο", derived, _;
    imperfect_mid_3: "~ῑετο", _, "~ῑεντο";
    imperfect_pass_2: _, "~ῑεσθον", "~ῑεσθε";
    imperfect_pass_3: _, "~ῑεσθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_opt_act_1: "~ειην", _, "~ειμεν";
    aorist_opt_act_2: "~ειης", _, _;
    aorist_opt_act_3: "~ειη", _, "~ειεν";
    aorist_opt_mid_1: "~ειμην", _, _;
    aorist_imperative_act_2: "~ες", _, "~ετε";
    aorist_imperative_act_3: _, _, "~εντων";
    aorist_imperative_mid_2: "~ου", "~εσθον", _;
    aorist_imperative_mid_3: _, _, "~εσθων";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Πειρᾰω: 6 words (κοπῐᾰω, ἀᾰω, ἐρᾰω, πειρᾰω, μειδῐᾰω, ἑστῐᾰω). Like Χραω, except in 41 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, ….
    conjugation!("πειρᾰω", 6, "~ᾰω", like Χραω;
    stem future_ind_act_1_sg: "~ᾱσ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾱθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ποιεω";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾱκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱμ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ᾱ- like βουλευω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_mid_1: "ἐ%ε~ᾱμην", _, _;
    pluperfect_mid_2: _, "ἐ%ε~ᾱσθον", _;
    pluperfect_mid_3: "ἐ%ε~ᾱτο", _, "ἐ%ε~ᾱντο";
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: derived, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Δαινῡμῐ: 6 words (δεικνῡμῐ, ὀρνῡμῐ, ὀμνῡμῐ, δαινῡμῐ, στορνῡμῐ, γνῡμῐ). Like Ζωννῡμῐ, except in 71 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δαινῡμῐ", 6, "~νῡμῐ", like Ζωννῡμῐ;
    stem lemma: "~ν- like σβεννῡμῐ";
    stem imperfect: "~ν- like σβεννῡμῐ";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_imperative_pass_2: derived, derived, derived;
    perfect_ind_mid_1: _, _, derived;
    perfect_ind_mid_2: _, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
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
    // Περαινω: 6 words (κραινω, καινω, ὑγῐαινω, ὑδραινω, περαινω, ῥῠπαινω). Like Εὐφραινω, except in 35 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("περαινω", 6, "~αινω", like Εὐφραινω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ᾰν- like φαινω";
    stem pass_: "~ᾰνθησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰνθητον- like ποιεω";
    stem pass: "~ᾰνθ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    ),
    // Λᾰγοθηρεω: 6 words (κρατεω, παιδεραστεω, φωνομᾰχεω, λᾰγοθηρεω, λᾰβρηγορεω, λᾰρκοφορεω). Like Ἀνῐστημῐ, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λᾰγοθηρεω", 6, "~ᾰ~εω", like Ἀνῐστημῐ;
    stem lemma: "~ᾰ~- like ποιεω";
    stem imperfect: "~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ποιεω";
    stem pass: "~ᾰ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ελα~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ελα~ημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ελα~η- like λᾰγοθηρεω";
    stem pluperfect_act: "~ελα~ηκ- like σκοπεω";
    stem pluperfect: "~ελα~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Βῐᾰζομαι: 6 words (στοχᾰζομαι, ἐργᾰζομαι, λᾰζομαι, ἀσπᾰζομαι, βῐᾰζομαι, ἰχθῠᾰζομαι). Like Φειδομαι, except in 57 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, ind_pass_2 du, ind_pass_3 du, ….
    conjugation!("βῐᾰζομαι", 6, "~ζομαι", like Φειδομαι;
    stem lemma: "~ζ- like βουλομαι";
    stem imperfect: "~ζ- like βουλομαι";
    stem future_ind_act_1_sg: "~σ- like ἑπομαι";
    stem aorist_ind_pass_1_sg: "~σθητον- like ποιεω";
    stem pass: "~σθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~σμ- like ἐχω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~σαι", _, "%ε~σθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_pass_2: _, _, "%ε~σθε";
    perfect_imperative_pass_3: "%ε~σθω", "%ε~σθων", "%ε~σθων";
    pluperfect_mid_2: "ἐ%ε~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~σθαι", _;
    ),
    // Δηλεομαι: 6 words (ἡγεομαι, δηλεομαι, μῑμεομαι, δῐηγεομαι, ὑφηγεομαι, εξηγεομαι). Like Μηκᾰομαι, except in 70 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 sg, ….
    conjugation!("δηλεομαι", 6, "~εομαι", like Μηκᾰομαι;
    stem future_ind_act_1_sg: "~ησ- like φειδομαι";
    stem pass_: "~ηθησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ποιεω";
    stem pass: "~ηθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ημ- like βουλευω";
    stem perfect_ind_mid_2_sg: "~η- like βουλευω";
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
    opt_mid_2: "~οιο", "~οισθον", _;
    opt_mid_3: "~οιτο", "~οισθην", "~οιντο";
    opt_pass_2: _, _, "~οισθε";
    present_imperative_mid_2: "~ου", _, "~εισθε";
    present_imperative_mid_3: _, _, "~εισθων";
    present_imperative_pass_2: _, _, "~εισθε";
    present_imperative_pass_3: "~εισθω", "~εισθων", "~εισθων";
    imperfect_mid_1: "ἐ~ουμην", _, "ἐ~ουμεθᾰ";
    imperfect_mid_2: "ἐ~ου", "ἐ~εισθον", _;
    imperfect_mid_3: "ἐ~ειτο", _, "ἐ~ουντο";
    imperfect_pass_2: _, _, "ἐ~εισθε";
    imperfect_pass_3: _, "ἐ~εισθην", _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, _;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: _, _, "~εισθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ουμενος";
    ),
    // Βδεω: 5 words (ἐμεω, ἀρκεω, τελεω, βδεω, νεικεω). Like Ὀρχεομαι, except in 51 cells: ind_act_3 pl, ind_mid_2 sg, ind_pass_2 sg, subj_act_3 pl, opt_act_1 sg, opt_act_1 pl, ….
    conjugation!("βδεω", 5, "~εω", like Ὀρχεομαι;
    stem future_ind_act_1_sg: "~- like φαινω";
    stem pass_: "~εσθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~εσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~εσ- like ποιεω";
    stem pass: "~εσθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~εσμ- like ἐχω";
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
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~εσθον", _;
    perfect_ind_mid_3: "%ε~εσται", _, "%ε~εσᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~εσαι", _, "%ε~εσθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~εσο", _, "%ε~εσθε";
    perfect_imperative_mid_3: _, _, "%ε~εσθων";
    perfect_imperative_pass_2: _, _, "%ε~εσθε";
    perfect_imperative_pass_3: "%ε~εσθω", "%ε~εσθων", "%ε~εσθων";
    pluperfect_mid_2: "ἐ%ε~εσο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~εσθαι", _;
    ),
    // Τρεπω: 5 words (τρεπω, σκεπω, ρρεπω, εκτρεπω, πρεπω). Like Ληγω, except in 63 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τρεπω", 5, "~επω", like Ληγω;
    stem lemma: "~επ- like βᾰπτῐζω";
    stem imperfect: "~επ- like ἐχω";
    stem future_ind_act_1_sg: "~εψ- like ἐχω";
    stem pass_: "~απησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~εψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~εφθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~εψ- like ἐχω";
    stem pass: "~εφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~οφ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~αμμ- like ἐχω";
    stem pluperfect_act: "~οφειν- like ποιεω";
    stem pluperfect: "~α- like τρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~αφθον", _;
    perfect_ind_mid_3: "%ε~απται", _, "%ε~αφᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~αψαι", _, "%ε~αφθε";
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
    pluperfect_mid_2: "ἐ%ε~αψο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "%ε~ᾱφθαι", _;
    ),
    // Μᾰρτῠρεω: 5 words (μᾰρτῠρεω, λοιδορεω, μᾰραυγεω, δονεω, κερτομεω). Like Ποιεω, except in 19 cells: future_perfect_ind_mid_1 sg, future_perfect_ind_mid_3 du, future_perfect_ind_pass_1 pl, future_perfect_ind_pass_2 sg, future_perfect_ind_pass_2 du, future_perfect_ind_pass_2 pl, ….
    conjugation!("μᾰρτῠρεω", 5, "~εω", like Ποιεω;
    stem aorist_ind_pass_1_sg: "~ηθητον- like ἐλπω";
    stem pass: "~ηθ- like μᾰρτῠρεω";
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
    // Ῐλᾰμβᾰνω: 5 words (ξῠλλᾰμβᾰνω, προκᾰτᾰλᾰμβᾰνω, ῐλᾰμβᾰνω, λλᾰμβᾰνω, ολᾰμβᾰνω). Like Δαμνημῐ, except in 58 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ῐλᾰμβᾰνω", 5, "~λᾰμβᾰνω", like Δαμνημῐ;
    stem lemma: "~λᾰμβᾰν- like βᾰπτῐζω";
    stem imperfect: "~ᾰμβᾰν- like ἐχω";
    stem future_ind_act_1_sg: "~ληψ- like ἑπομαι";
    stem pass_: "~ληφθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰβ- like προκᾰτᾰλᾰμβᾰνω";
    stem aorist_ind_pass_1_sg: "~ηφθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~λᾰβ- like ἀναιρεω";
    stem pass: "~ληφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηφ- like προκᾰτᾰλᾰμβᾰνω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: _, _, "ἐι~ημμεθᾰ";
    perfect_ind_mid_2: _, "ἐι~ηφθον", _;
    perfect_ind_mid_3: "ἐι~ηπται", _, "ἐι~ηφᾰται";
    perfect_ind_pass_1: "ἐι~ημμαι", _, _;
    perfect_ind_pass_2: "ἐι~ηψαι", _, "ἐι~ηφθε";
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
    // Εἰμῐ: 5 words (εἰμῐ, δῐδωμῐ, ἠμῐ, ὀλλῡμῐ, προδῐδωμῐ). Like Δαμνημῐ, except in 71 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("εἰμῐ", 5, "~μῐ", like Δαμνημῐ;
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
    subj_mid_2: _, derived, _;
    subj_mid_3: _, _, derived;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, _, derived;
    subj_pass_3: derived, _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, _, derived;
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
    // Σειμι: 5 words (ἐξειμι, ἀπειμι, κᾰτειμῐ, προειμι, σειμι). Like Εἰμῐ, except in 30 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("σειμι", 5, "~ειμι", like Εἰμῐ;
    ind_act_1: "~ειμι", _, "~ῐμεν";
    ind_act_2: "~ει", "~ῐτον", _;
    ind_act_3: "~εισῐ|~εισῐν", _, "~ῐᾱσῐ|~ῐᾱσῐν";
    subj_act_1: "~ῐω", _, "~ῐωμεν";
    subj_act_2: "~ῐῃς", "~ῐητον", _;
    subj_act_3: "~ῐῃ", _, "~ῐωσῐ|~ῐωσῐν";
    opt_act_1: "~ῐοιμῐ", _, "~ῐοιμεν";
    opt_act_2: "~ῐοις", "~ῐοιτον", _;
    opt_act_3: "~ῐοι", "~ῐοιτην", _;
    present_imperative_act_2: "~ῐθῐ", _, "~ῐτε";
    present_imperative_act_3: _, _, "~ῐοντων";
    imperfect_act_1: "~ῃᾰ|~ῃειν", _, "~ῃμεν";
    imperfect_act_2: "~ῃεισθᾰ|~ῃεις", "~ῃτον", "~ῃτε";
    imperfect_act_3: "~ῃειν|~ῃει", _, "~ῃσᾰν|~ῃεσᾰν";
    infinitive_pres: "~ῐεναι", _, _;
    participle_pres: "~ῐων", _, _;
    ),
    // Κορινθιαζομαι: 5 words (ἀγωνιζομαι, κορινθιαζομαι, νισσομαι, αἰνισσομαι, οκοριζομαι). Like Βδᾰλλω, except in 142 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("κορινθιαζομαι", 5, "~ι~ομαι", like Βδᾰλλω;
    ind_act_1: "~ι~ομαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_1: "~ῐ~ομαι", _, "~ῐ~ομεθᾰ";
    ind_mid_2: "~ῐ~ῃ", "~ῐ~εσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, "~ῐ~εσθε";
    ind_pass_3: "~ῐ~εται", derived, "~ῐ~ονται";
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ῐ~ωμαι", _, _;
    subj_mid_2: "~ῐ~ῃ", "~ῐ~ησθον", _;
    subj_mid_3: _, _, "~ῐ~ωνται";
    subj_pass_1: derived, _, "~ῐ~ωμεθᾰ";
    subj_pass_2: "~ῐ~ῃ", _, "~ῐ~ησθε";
    subj_pass_3: "~ῐ~ηται", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: "~ῐ~οιμην", _, "~ῐ~οιμεθᾰ";
    opt_mid_2: "~ῐ~οιο", "~ῐ~οισθον", _;
    opt_mid_3: "~ῐ~οιτο", "~ῐ~οισθην", "~ῐ~οιντο";
    opt_pass_2: _, _, "~ῐ~οισθε";
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: "~ῐ~ου", derived, "~ῐ~εσθε";
    present_imperative_mid_3: _, _, "~ῐ~εσθων";
    present_imperative_pass_2: _, derived, "~ῐ~εσθε";
    present_imperative_pass_3: "~ῐ~εσθω", "~ῐ~εσθων", "~ῐ~εσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, _, _;
    imperfect_mid_3: derived, _, derived;
    imperfect_pass_2: _, derived, derived;
    imperfect_pass_3: _, derived, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_subj_pass_3: derived, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_opt_mid_1: derived, _, _;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    aorist_imperative_mid_2: derived, derived, _;
    aorist_imperative_mid_3: _, _, derived;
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
    infinitive_pres: derived, _, "~ῐ~εσθαι";
    infinitive_aor: derived, _, _;
    participle_pres: derived, _, "~ῐ~ομενος";
    participle_aor: derived, derived, _;
    ),
    // Ξηραινω: 5 words (ποιμαινω, χλῑαινω, λῑμαινω, ξηραινω, ῐφαινω). Like Εὐφραινω, except in 91 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ξηραινω", 5, "~αινω", like Εὐφραινω;
    stem lemma: "~αιν- like βᾰπτῐζω";
    stem aorist_ind_act_1_sg: "~αν- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ασμ- like στηρῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_1: "~ανω", _, _;
    aorist_subj_act_2: _, _, "~ανητε";
    aorist_subj_act_3: "~ανῃ", "~ανητον", _;
    aorist_subj_mid_1: _, _, "~ανωμεθᾰ";
    aorist_subj_mid_2: _, "~ανησθον", _;
    aorist_opt_act_1: "~αναιμῐ", _, "~αναιμεν";
    aorist_opt_act_2: "~ανειᾰς", _, _;
    aorist_opt_act_3: "~ανειε", _, "~ανειᾰν";
    aorist_opt_mid_1: "~αναιμην", _, _;
    aorist_imperative_act_2: "~ανον", _, "~ανᾰτε";
    aorist_imperative_act_3: _, _, "~ανᾰντων";
    aorist_imperative_mid_2: "~αναι", "~ανᾰσθον", _;
    aorist_imperative_mid_3: _, _, "~ανᾰσθων";
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_2: _, "ἐ~ανθον", _;
    perfect_ind_mid_3: "ἐ~ανται", _, "ἐ~ανᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~ανσαι", _, "ἐ~ανθε";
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: "ἐ~ανσο", _, "ἐ~ανθε";
    perfect_imperative_mid_3: _, _, "ἐ~ανθων";
    perfect_imperative_pass_2: _, _, "ἐ~ανθε";
    perfect_imperative_pass_3: "ἐ~ανθω", "ἐ~ανθων", "ἐ~ανθων";
    pluperfect_mid_1: "ἐ~ασμην", _, _;
    pluperfect_mid_2: "ἐ~ανσο", "ἐ~ανθον", _;
    pluperfect_mid_3: "ἐ~αντο", _, "ἐ~ανᾰτο";
    pluperfect_pass_1: _, _, "ἐ~ασμεθᾰ";
    pluperfect_pass_2: _, _, "ἐ~ανθε";
    pluperfect_pass_3: _, "ἐ~ανθην", _;
    infinitive_perf: _, "ἐ~ᾱνθαι", _;
    participle_aor: "~ανᾱς", "~ανᾰμενος", _;
    ),
    // Ᾰκᾰλεω: 5 words (ᾰκᾰλεω, αφορεω, ᾰνθρωπεω, ᾰνᾰχωρεω, ασκοπεω). Like Ᾰφερω, except in 86 cells: ind_act_1 pl, ind_act_2 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ….
    conjugation!("ᾰκᾰλεω", 5, "ᾰ~εω", like Ᾰφερω;
    stem future_ind_act_1_sg: "~ησ- like ᾰφερω";
    stem aorist_ind_act_1_sg: "~ησ- like ᾰφερω";
    stem aorist_subj_act_1_sg: "~ησ- like ᾰφερω";
    stem pass: "~ηθ- like ᾰφερω";
    stem perfect_ind_act_1_sg: "~ηκ- like ᾰφερω";
    stem perfect_ind_mid_1_sg: "~ημ- like ᾰφερω";
    ind_act_1: _, _, "ἀ~ουμεν";
    ind_act_2: _, "ἀ~ειτον", _;
    ind_mid_1: "ἀ~ουμαι", _, "ἀ~ουμεθᾰ";
    ind_mid_2: "ἀ~ει", _, _;
    ind_mid_3: _, "ἀ~εισθον", _;
    ind_pass_2: _, "ἀ~εισθον", "ἀ~εισθε";
    ind_pass_3: "ἀ~ειται", "ἀ~εισθον", "ἀ~ουνται";
    opt_act_1: "ἀ~οιην", _, _;
    opt_act_2: "ἀ~οιης", _, _;
    opt_act_3: "ἀ~οιη", _, _;
    present_imperative_act_2: "ἀ~ει", _, "ἀ~ειτε";
    present_imperative_act_3: _, _, "ἀ~ουντων";
    present_imperative_mid_2: _, "ἀ~εισθον", "ἀ~εισθε";
    present_imperative_mid_3: _, _, "ἀ~εισθων";
    present_imperative_pass_2: _, "ἀ~εισθον", "ἀ~εισθε";
    present_imperative_pass_3: "ἀ~εισθω", "ἀ~εισθων", "ἀ~εισθων";
    imperfect_act_1: "η~ουν", _, _;
    imperfect_act_2: "η~εις", "η~ειτον", "η~ειτε";
    imperfect_act_3: "η~ει", _, "η~ουν";
    imperfect_mid_1: "η~ουμην", _, "η~ουμεθᾰ";
    imperfect_mid_3: "η~ειτο", _, "η~ουντο";
    imperfect_pass_2: _, "η~εισθον", "η~εισθε";
    imperfect_pass_3: _, "η~εισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: "ἀ~ηθησομαι", _, _;
    future_ind_pass_3: _, "ἀ~ηθησεσθον", _;
    aorist_ind_pass_2: _, "η~ηθητον", _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "η~ησθον", _;
    perfect_ind_mid_3: "η~ηται", _, "η~ηνται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "η~ησαι", _, "η~ησθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "η~ησο", _, "η~ησθε";
    perfect_imperative_mid_3: _, _, "η~ησθων";
    perfect_imperative_pass_2: _, _, "η~ησθε";
    perfect_imperative_pass_3: "η~ησθω", "η~ησθων", "η~ησθων";
    pluperfect_act_1: derived, _, _;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: _, _, derived;
    pluperfect_pass_2: _, _, derived;
    pluperfect_pass_3: _, derived, _;
    infinitive_pres: _, _, "ἀ~εισθαι";
    infinitive_perf: _, "η~ησθαι", _;
    participle_pres: _, _, "ἀ~ουμενος";
    ),
    // Βαινω: 5 words (βαινω, βᾰμβαινω, εἰσᾰνᾰβαινω, ἐπαλθαινω, εκβαινω). Like Σημαινω, except in 57 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_1 sg, future_ind_pass_3 du, aorist_subj_act_1 sg, aorist_subj_act_2 pl, ….
    conjugation!("βαινω", 5, "~αινω", like Σημαινω;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~η- like βαινω";
    stem aorist_ind_pass_1_sg: "~ᾰθητον- like ποιεω";
    stem pass: "~ᾰθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εβηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εβᾰμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εβᾰ- like λᾰγοθηρεω";
    stem pluperfect: "~εβᾰ- like σκοπεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: _, _, "~ητε";
    aorist_subj_act_3: "~ῃ", "~ητον", _;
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
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Κοπτω: 5 words (κοπτω, τῠπτω, βλᾰπτω, σκωπτω, δρωπτω). Like Θρῠπτω, except in 35 cells: future_ind_pass_2 sg, aorist_subj_pass_3 pl, aorist_opt_pass_1 pl, aorist_opt_pass_2 du, aorist_opt_pass_2 pl, aorist_opt_pass_3 du, ….
    conjugation!("κοπτω", 5, "~πτω", like Θρῠπτω;
    stem pass_: "~πησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~πητον- like ποιεω";
    stem pass: "~π- like θᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like ποιεω";
    stem pluperfect_act: "~φ- like χρημᾰτῐζω";
    future_ind_pass_2: derived, _, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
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
    // Λειβω: 5 words (στειβω, λειβω, ἀμειβω, σεβω, στιλβω). Like Δαμνημῐ, except in 26 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λειβω", 5, "~βω", like Δαμνημῐ;
    stem lemma: "~β- like βᾰπτῐζω";
    stem imperfect: "~β- like ἐχω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Σκηπτω: 5 words (ῥᾰπτω, δᾰπτω, σκᾰπτω, ρρῑπτω, ρρᾰπτω). Like Θρῠπτω, except in 51 cells: imperfect_mid_2 du, imperfect_pass_2 du, future_ind_pass_2 sg, aorist_subj_act_3 pl, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, ….
    conjugation!("σκηπτω", 5, "~πτω", like Θρῠπτω;
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φ- like θᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~μμ- like σκοπεω";
    imperfect_mid_2: _, "ἐ~πτεσθον", _;
    imperfect_pass_2: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_mid_2: _, "ἐ~φθον", _;
    perfect_ind_mid_3: "ἐ~πται", _, "ἐ~φᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~ψαι", _, "ἐ~φθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἐ~ψο", _, "ἐ~φθε";
    perfect_imperative_mid_3: _, _, "ἐ~φθων";
    perfect_imperative_pass_2: _, _, "ἐ~φθε";
    perfect_imperative_pass_3: "ἐ~φθω", "ἐ~φθων", "ἐ~φθων";
    pluperfect_act_1: "ἐ~φειν", _, _;
    pluperfect_mid_1: "ἐ~μμην", _, _;
    pluperfect_mid_2: "ἐ~ψο", "ἐ~φθον", _;
    pluperfect_mid_3: "ἐ~πτο", _, "ἐ~φᾰτο";
    pluperfect_pass_1: _, _, "ἐ~μμεθᾰ";
    pluperfect_pass_2: _, _, "ἐ~φθε";
    pluperfect_pass_3: _, "ἐ~φθην", _;
    infinitive_perf: _, "ἐ~φθαι", _;
    ),
    // Κηδευω: 5 words (ἀμορβευω, σκῡλευω, κῠβευω, κηδευω, τυμβευω). Like Μνημονευω, except in 27 cells: perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, perfect_ind_pass_3 pl, ….
    conjugation!("κηδευω", 5, "~ω", like Μνημονευω;
    stem perfect_ind_act_1_sg: "~κ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~μ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~- like λᾰγοθηρεω";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_pass_2: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Θλαω: 4 words (ἀγαλλιαω, θλαω, ἐλᾰω, νεᾰω). Like Πειρᾰω, except in 55 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_act_1 sg, aorist_subj_act_2 pl, aorist_subj_act_3 sg, aorist_subj_act_3 du, ….
    conjugation!("θλαω", 4, "~αω", like Πειρᾰω;
    stem future_ind_act_1_sg: "~ασ- like ἐχω";
    stem pass_: "~ασθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ασ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ασθητον- like ποιεω";
    stem pass: "~ασθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ακ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~αμ- like ἐχω";
    stem pluperfect_act: "~ακειν- like ποιεω";
    stem pluperfect: "~α- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~ασω", _, _;
    aorist_subj_act_2: _, _, "~ασητε";
    aorist_subj_act_3: "~ασῃ", "~ασητον", derived;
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
    perfect_ind_mid_2: _, "%ε~ασθον", _;
    perfect_ind_mid_3: "%ε~αται", _, "%ε~ανται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ασαι", _, "%ε~ασθε";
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
    pluperfect_mid_2: "ἐ%ε~ασο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    participle_aor: "~ασᾱς", "~ασᾰμενος", _;
    ),
    // Μηκᾰομαι2: 4 words (ἰᾰομαι, θεᾰομαι, ἀκροᾰομαι, αἰτῐᾰομαι). Like Μηκᾰομαι, except in 35 cells: ind_act_1 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_2 du, imperfect_pass_3 sg, ….
    conjugation!("μηκᾰομαι", 4, "~ᾰομαι", like Μηκᾰομαι;
    stem imperfect: "~- like μηκᾰομαι";
    stem future_ind_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass_: "~ᾱθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾱσ- like μηκᾰομαι";
    stem aorist_ind_pass_1_sg: "~ᾱθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾱσ- like ἑπομαι";
    stem pass: "~ᾱθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ᾱμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ᾱ- like ἀναιρεω";
    ind_act_1: "~ᾰομαι", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Κτῐζω: 4 words (σπιζω, φᾰντᾰζω, διστᾰζω, στᾰσῐᾰζω). Like Ψηφῐζω, except in 2 cells: future_ind_act_3 du, future_ind_mid_3 du.
    conjugation!("κτῐζω", 4, "~ζω", like Ψηφῐζω;
    stem future_ind_act_1_sg: "~σ- like ποιεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
    // Ἀνᾰπτω: 4 words (ἀνᾰπτω, ἐξᾰπτω, καθᾰπτω, ῐσῠνᾰπτω). Like Ληγω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀνᾰπτω", 4, "~ᾰπτω", like Ληγω;
    stem lemma: "~ᾰπτ- like χρημᾰτῐζω";
    stem imperfect: "~ηπτ- like ἐλπω";
    stem future_ind_act_1_sg: "~ᾰψ- like ποιεω";
    stem pass_: "~ᾰφθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ηψ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ηφθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰψ- like ποιεω";
    stem pass: "~ᾰφθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ημμ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~η- like ἀνᾰπτω";
    stem pluperfect: "~η- like ἀνᾰπτω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Σταθμαω: 4 words (χαλαω, καθοραω, προᾰπανταω, σταθμαω). Like Ἀνῐστημῐ, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("σταθμαω", 4, "~α~αω", like Ἀνῐστημῐ;
    stem lemma: "~ᾰ~- like φοιτᾰω";
    stem pass_: "~ᾰ~ησθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ησθητον- like ποιεω";
    stem pass: "~ᾰ~ησθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ημ- like στηρῐζω";
    stem perfect_ind_mid_2_sg: "~ᾰ~η- like ψᾱω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    infinitive_perf: _, _, derived;
    ),
    // Ἐκκᾰλεω: 4 words (προκᾰλεω, ἐγκᾰλεω, ἐκκᾰλεω, πᾰρᾰκᾰλεω).
    conjugation!("ἐκκᾰλεω", 4, "~~κᾰ~εω";
    stem lemma: "~~κᾰ~- like προκᾰλεω";
    stem imperfect: "~ξε~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~~κᾰ~εσ- like ἐχω";
    stem pass_: "~~κ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξε~ᾰ~εσ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ξε~~ηθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~κᾰ~εσ- like ἐχω";
    stem pass: "~~κ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~κεκ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~κεκ~ημ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~~κεκ~η- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Μαχομαι: 4 words (μαχομαι, πῠνθανομαι, εχθανομαι, παζομαι). Like Κορινθιαζομαι, except in 68 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 sg, ….
    conjugation!("μαχομαι", 4, "~α~ομαι", like Κορινθιαζομαι;
    stem imperfect: "~ᾰ~- like βουλομαι";
    stem future_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ᾰ~εσ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~εμᾰ~ημ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εμᾰ~η- like ἀναιρεω";
    ind_act_1: "~α~ομαι", _, _;
    ind_mid_1: "~ᾰ~ομαι", _, "~ᾰ~ομεθᾰ";
    ind_mid_2: "~ᾰ~ῃ|~ᾰ~ει", "~ᾰ~εσθον", _;
    ind_pass_2: "~ᾰ~ῃ", _, "~ᾰ~εσθε";
    ind_pass_3: "~ᾰ~εται", _, "~ᾰ~ονται";
    subj_mid_1: "~ᾰ~ωμαι", _, _;
    subj_mid_2: "~ᾰ~ῃ", "~ᾰ~ησθον", _;
    subj_mid_3: _, _, "~ᾰ~ωνται";
    subj_pass_1: _, _, "~ᾰ~ωμεθᾰ";
    subj_pass_2: "~ᾰ~ῃ", _, "~ᾰ~ησθε";
    subj_pass_3: "~ᾰ~ηται", _, _;
    opt_mid_1: "~ᾰ~οιμην", _, "~ᾰ~οιμεθᾰ";
    opt_mid_2: "~ᾰ~οιο", "~ᾰ~οισθον", _;
    opt_mid_3: "~ᾰ~οιτο", "~ᾰ~οισθην", "~ᾰ~οιντο";
    opt_pass_2: _, _, "~ᾰ~οισθε";
    present_imperative_mid_2: "~ᾰ~ου", _, "~ᾰ~εσθε";
    present_imperative_mid_3: _, _, "~ᾰ~εσθων";
    present_imperative_pass_2: _, _, "~ᾰ~εσθε";
    present_imperative_pass_3: "~ᾰ~εσθω", "~ᾰ~εσθων", "~ᾰ~εσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    infinitive_pres: _, _, "~ᾰ~εσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "~ᾰ~ομενος";
    ),
    // Κυκλοω: 4 words (κυκλοω, γυμνοω, ἐκλυτροω, ολυτροω). Like Σταθμαω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κυκλοω", 4, "~υ~οω", like Σταθμαω;
    stem lemma: "~ῠ~- like γῡροω";
    stem imperfect: "~ῠ~ου- like γῡροω";
    stem future_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass_: "~ῠ~ωθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~ωσ- like ἐχω";
    stem pass: "~ῠ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εκῠ~ωκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εκῠ~ωμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εκῠ~ω- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ψᾱω: 4 words (δῐψᾱω, νᾱω, ψᾱω, σμᾰω). Like Νῑκαω, except in 80 cells: ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
    conjugation!("ψᾱω", 4, "~ᾱω", like Νῑκαω;
    stem perfect_ind_mid_1_sg: "~ημ- like στηρῐζω";
    stem perfect_ind_mid_2_sg: "~η- like ψᾱω";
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
    imperfect_act_2: "ἐ~ης", "ἐ~ητον", "ἐ~ητε";
    imperfect_act_3: "ἐ~η", _, _;
    imperfect_mid_3: "ἐ~ητο", _, _;
    imperfect_pass_2: _, "ἐ~ησθον", "ἐ~ησθε";
    imperfect_pass_3: _, "ἐ~ησθην", _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: "~ην", _, "~ησθαι";
    infinitive_perf: _, _, derived;
    ),
    // Ἐνῐστημῐ: 4 words (ἐξῐστημῐ, κᾰθῐστημῐ, ἐνῐστημῐ, περῐῐστημῐ). Like Ἀνῐστημῐ, except in 41 cells: ind_act_3 sg, ind_act_3 pl, subj_act_3 pl, opt_act_1 pl, opt_act_2 du, opt_act_2 pl, ….
    conjugation!("ἐνῐστημῐ", 4, "~ῐ~ημῐ", like Ἀνῐστημῐ;
    stem future_ind_act_1_sg: "~~ᾱσ- like κᾰθῐστημῐ";
    stem aorist_subj_act_1_sg: "~~ησ- like ἐχω";
    stem pass: "~~ᾰθ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ε~ᾰμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ε~ᾰ- like ἀναιρεω";
    ind_act_3: "~ῐ~ησῐ", _, "~ῐ~ᾱσῐ";
    subj_act_3: _, _, "~ῐ~ωσῐ";
    opt_act_1: _, _, "~ῐ~αιμεν";
    opt_act_2: _, "~ῐ~αιτον", derived;
    opt_act_3: _, "~ῐ~αιτην", derived;
    present_imperative_mid_2: "~ῐ~ᾰσο", _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Βᾰθῠνω: 4 words (βᾰρῠνω, βᾰθῠνω, πλᾰτῠνω, βρᾰδῠνω). Like Νεμω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("βᾰθῠνω", 4, "~ᾰ~ῠνω", like Νεμω;
    stem lemma: "~ᾰ~ῠν- like βᾰπτῐζω";
    stem imperfect: "~ᾰ~ῠν- like ἐχω";
    stem future_ind_act_1_sg: "~ᾰ~ῠν- like φαινω";
    stem aorist_ind_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ῡνθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ῡν- like ἐχω";
    stem pass: "~ᾰ~ῡνθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~εβᾱ~ῠγκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εβᾰ~ῡσμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εβᾰ~ῡσ- like ἐλπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Κολᾰπτω: 4 words (κλεπτω, κᾰλῠπτω, ῥῑπτω, κολᾰπτω). Like Θρῠπτω, except in 14 cells: perfect_ind_act_1 sg, perfect_ind_act_3 du, perfect_ind_mid_3 pl, perfect_subj_act_3 du, perfect_opt_act_1 pl, perfect_opt_act_2 sg, ….
    conjugation!("κολᾰπτω", 4, "~πτω", like Θρῠπτω;
    stem pass_: "~φθησ- like ποιεω";
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, _, "%ε~πᾰται";
    perfect_subj_act_3: _, derived, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    ),
    // Στεινω: 4 words (ἐκτεινω, τεινω, θεινω, στεινω). Like Βαινω, except in 60 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("στεινω", 4, "~εινω", like Βαινω;
    stem lemma: "~ειν- like βᾰπτῐζω";
    stem imperfect: "~ειν- like ἐχω";
    stem future_ind_act_1_sg: "~εν- like φαινω";
    stem pass_: "~ᾰθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ειν- like ἐχω";
    stem aorist_subj_act_1_sg: "~ειν- like ἐχω";
    stem perfect_ind_act_1_sg: "~ετᾰκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ετᾰμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ετᾰ- like εὐλογεω";
    stem pluperfect: "~ετᾰ- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Φρᾰζω: 3 words (φρᾰζω, θαυμᾰζω, χειμᾰζω). Like Πειρᾰζω, except in 5 cells: pluperfect_mid_2 sg, pluperfect_pass_1 sg, pluperfect_pass_2 du, pluperfect_pass_3 sg, pluperfect_pass_3 pl.
    conjugation!("φρᾰζω", 3, "~ζω", like Πειρᾰζω;
    stem pluperfect_act: "~κ- like χρημᾰτῐζω";
    stem pluperfect: "~- like χρημᾰτῐζω";
    pluperfect_mid_2: "ἐ%ε~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Ἐργω: 3 words (ἐργω, εἰργω, κᾰτειργω). Like Ληγω, except in 57 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐργω", 3, "~γω", like Ληγω;
    stem lemma: "~γ- like χρημᾰτῐζω";
    stem imperfect: "~γ- like ἀειρω";
    stem future_ind_act_1_sg: "~ξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ξ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~χθητον- like ἐλπω";
    stem perfect_ind_mid_1_sg: "~γμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~- like κᾰτειργω";
    stem pluperfect: "~- like κᾰτειργω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Εὐλαβεομαι: 3 words (πλουτοκρᾰτεομαι, δημοκρᾰτεομαι, εὐλαβεομαι). Like Λᾰγοθηρεω, except in 36 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_mid_3 du, ….
    conjugation!("εὐλαβεομαι", 3, "~ᾰ~εομαι", like Λᾰγοθηρεω;
    stem imperfect: "~ᾰ~- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ηθητον- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~ημ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~α~η- like βουλευω";
    stem pluperfect_act: "~ᾰ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~η- like ποιεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἰαινω: 3 words (σαιρω, ἐναιρω, ἐξαιρω). Like Κορινθιαζομαι, except in 28 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, ….
    conjugation!("ἰαινω", 3, "~αι~ω", like Κορινθιαζομαι;
    stem lemma: "~αι~- like χρημᾰτῐζω";
    stem imperfect: "~αι~- like ἀειρω";
    stem aorist_ind_act_1_sg: "~η~- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~α~θητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~η~- like ποιεω";
    stem pass: "~α~θ- like ἐχω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Γρᾰφω: 3 words (γρᾰφω, ἐρεφω, γλῠφω). Like Θρῠπτω, except in 57 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("γρᾰφω", 3, "~φω", like Θρῠπτω;
    stem lemma: "~φ- like ἐχω";
    stem imperfect: "~φ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ψ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~φητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ψ- like ἐχω";
    stem pass: "~φ- like θᾰλλω";
    stem perfect_ind_act_1_sg: "~φ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~μμ- like ἐχω";
    stem pluperfect_act: "~φειν- like ποιεω";
    stem pluperfect: "~- like τρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_2: "~ψῃ", _, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_mid_2: "ἐ%ε~ψο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    ),
    // Πῑαινω: 3 words (μᾰραινω, πημαινω, πῑαινω). Like Περαινω, except in 7 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_pass_1 sg, ….
    conjugation!("πῑαινω", 3, "~αινω", like Περαινω;
    stem imperfect: "~αιν- like πῑαινω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    ),
    // Ἐρωτᾰω: 3 words (ἐρωτᾰω, ἐρευνᾰω, ἐμπολᾰω). Like Ληγω, except in 109 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἐρωτᾰω", 3, "ἐ~ᾰω", like Ληγω;
    stem future_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem pass_: "~ηθησ- like ἐρωτᾰω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐρωτᾰω";
    stem pass: "~ηθ- like ὠνεομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ἐρωτᾰω";
    stem perfect_ind_mid_1_sg: "~ημ- like ἐρωτᾰω";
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
    subj_mid_2: _, "ἐ~ᾱσθον", _;
    subj_mid_3: _, _, "ἐ~ωνται";
    subj_pass_1: "ἐ~ωμαι", _, "ἐ~ωμεθᾰ";
    subj_pass_2: _, _, "ἐ~ᾱσθε";
    subj_pass_3: "ἐ~ᾱται", _, _;
    opt_act_1: "ἐ~ῳην|ἐ~ῳμῐ", _, "ἐ~ῳμεν|ἐ~ῳημεν";
    opt_act_2: "ἐ~ῳης|ἐ~ῳς", "ἐ~ῳτον|ἐ~ῳητον", "ἐ~ῳτε|ἐ~ῳητε";
    opt_act_3: "ἐ~ῳη|ἐ~ῳ", "ἐ~ῳτην|ἐ~ῳητην", "ἐ~ῳεν|ἐ~ῳησᾰν";
    opt_mid_1: "ἐ~ῳμην", _, "ἐ~ῳμεθᾰ";
    opt_mid_2: "ἐ~ῳο", "ἐ~ῳσθον", _;
    opt_mid_3: "ἐ~ῳτο", "ἐ~ῳσθην", "ἐ~ῳντο";
    opt_pass_2: _, _, "ἐ~ῳσθε";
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
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_act_1: "ἠ~ηκειν", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_pres: "ἐ~ᾱν", _, "ἐ~ᾱσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: "ἐ~ων", _, "ἐ~ωμενος";
    ),
    // Ἀνᾰζω: 3 words (ζω, ἀποζω, ἀνᾰζω). Like Εἰμῐ, except in 36 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ἀνᾰζω", 3, "~ω", like Εἰμῐ;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
    ind_act_1: "~ω", _, "~ωμεν";
    ind_act_2: "~ῃς", "~ητον", _;
    ind_act_3: "~ῃ", _, "~ωσῐ|~ωσῐν";
    subj_act_1: "~ω", _, "~ωμεν";
    subj_act_2: "~ῃς", "~ητον", _;
    subj_act_3: "~ῃ", _, "~ωσῐ|~ωσῐν";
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
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: "~ην", _, _;
    participle_pres: "~ων", _, _;
    ),
    // Ἐπαινεω: 3 words (ἐπαινεω, πᾰραινεω, απαιδεραστεω). Like Ἰαινω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἐπαινεω", 3, "~αι~εω", like Ἰαινω;
    stem lemma: "~αι~- like προκᾰλεω";
    stem imperfect: "~ῃ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~αι~εσ- like ἐχω";
    stem pass_: "~αι~εθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῃ~εσ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ῃ~εθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~αι~εσ- like ἐχω";
    stem pass: "~αι~εθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῃ~εκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ῃ~ημ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ῃ~η- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Γελᾰω: 3 words (σπᾰω, κλᾰω, γελᾰω). Like Νῑκαω, except in 43 cells: future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, perfect_ind_act_1 sg, perfect_ind_act_3 du, ….
    conjugation!("γελᾰω", 3, "~ᾰω", like Νῑκαω;
    stem future_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass_: "~ᾰσθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰσθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰσ- like ποιεω";
    stem pass: "~ᾰσθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ᾰσμ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ᾰσ- like χεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_perf: _, _, derived;
    ),
    // Μᾰρνᾰμαι: 3 words (ἐρᾰμαι, μᾰρνᾰμαι, ἀγᾰμαι). Like Δαμνημῐ, except in 41 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("μᾰρνᾰμαι", 3, "~ᾰμαι", like Δαμνημῐ;
    ind_act_1: "~ᾰμαι", _, derived;
    ind_act_2: derived, derived, _;
    ind_act_3: derived, _, derived;
    ind_mid_2: _, "~ᾰσθον", _;
    ind_mid_3: _, derived, _;
    ind_pass_2: _, derived, _;
    ind_pass_3: _, derived, _;
    subj_act_1: derived, _, derived;
    subj_act_2: derived, _, _;
    subj_act_3: derived, derived, derived;
    subj_mid_1: "~ωμαι", _, _;
    subj_mid_2: "~ῃ", _, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: "~ῃ", _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    present_imperative_act_2: derived, _, derived;
    present_imperative_act_3: _, _, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: _, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    imperfect_mid_2: _, "ἐ~ᾰσθον", _;
    imperfect_pass_2: _, derived, _;
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Νεκραγωγεω: 3 words (κατοικεω, νεκραγωγεω, πᾰνηγῠρῐαρχεω). Like Λᾰγοθηρεω, except in 55 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, future_ind_act_3 du, ….
    conjugation!("νεκραγωγεω", 3, "~α~εω", like Λᾰγοθηρεω;
    stem imperfect: "~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ησ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ηθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ᾰ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ημ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~ᾰ~η- like εὐλογεω";
    stem pluperfect: "~ᾰ~η- like εὐλογεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_act_1: "~ᾰ~ηκειν", _, _;
    pluperfect_act_2: derived, _, _;
    pluperfect_act_3: derived, _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    ),
    // Κῠβισταω: 3 words (μεριμναω, κῠβισταω, λιστραω). Like Κορινθιαζομαι, except in 56 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, ….
    conjugation!("κῠβισταω", 3, "~ι~αω", like Κορινθιαζομαι;
    stem lemma: "~ῐ~- like φοιτᾰω";
    stem imperfect: "~ῐ~- like φοιτᾰω";
    stem future_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ῐ~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῐ~ημ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ῐ~η- like νῑκαω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Φλῡω: 3 words (πτῡω, μῡω, φλῡω). Like Λῡω, except in 48 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, aorist_subj_pass_3 pl, ….
    conjugation!("φλῡω", 3, "~ῡω", like Λῡω;
    stem future_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσ- like ποιεω";
    stem perfect_ind_act_1_sg: "~εμῡκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~εμῡμ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~εμ- like φλῡω";
    stem pluperfect: "~εμῠ- like σκοπεω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    ),
    // Γκειμαι: 3 words (προκειμαι, ξυγκειμαι, γκειμαι). Like Κορινθιαζομαι, except in 39 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("γκειμαι", 3, "~~ειμαι", like Κορινθιαζομαι;
    ind_act_1: "~~ειμαι", _, _;
    ind_mid_1: "~~ειμαι", _, "~~ειμεθα";
    ind_mid_2: "~~εισαι", "~~εισθον", _;
    ind_pass_2: _, _, derived;
    ind_pass_3: derived, _, derived;
    subj_mid_1: "~~ωμαι", _, _;
    subj_mid_2: "~~εῃ", "~~εησθον", _;
    subj_mid_3: _, _, "~~εωνται";
    subj_pass_1: _, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, _;
    opt_mid_1: "~~οιμην", _, "~~οιμεθᾰ";
    opt_mid_2: "~~οιο", "~~οισθον", _;
    opt_mid_3: "~~οιτο", "~~οισθην", "~~οιντο";
    opt_pass_2: _, _, derived;
    present_imperative_mid_2: "~~εισο", _, "~~εισθον";
    present_imperative_mid_3: _, _, "~~εισθων";
    present_imperative_pass_2: _, _, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_mid_1: "~ε~ειμην", _, "~ε~ειμεθα";
    imperfect_mid_2: "~ε~εισο", "~ε~εισθον", _;
    imperfect_mid_3: "~ε~ειτο", _, "~ε~εατο";
    infinitive_pres: _, _, derived;
    participle_pres: _, _, derived;
    ),
    // Θλῑβω: 3 words (τρῑβω, θλῑβω, φλῑβω). Like Τᾰσσω, except in 83 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("θλῑβω", 3, "~ῑβω", like Τᾰσσω;
    stem lemma: "~ῑβ- like χρημᾰτῐζω";
    stem imperfect: "~ῑβ- like βουλευω";
    stem future_ind_act_1_sg: "~ιψ- like ποιεω";
    stem pass_: "~ῐβησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ιψ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ιφθητον- like ποιεω";
    stem pass: "~ιφθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ῐφ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῑμμ- like ἐχω";
    stem pluperfect_act: "~ῐφ- like χρημᾰτῐζω";
    stem pluperfect: "~ῐ- like τρεπω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_1: "~ιψω", _, _;
    aorist_subj_act_2: _, _, "~ιψητε";
    aorist_subj_act_3: "~ιψῃ", "~ιψητον", "~ιψωσῐ|~ιψωσῐν";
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
    perfect_ind_mid_2: _, "%ε~ῑφθον", _;
    perfect_ind_mid_3: "%ε~ῑπται", _, "%ε~ῑφᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ῑψαι", _, "%ε~ῑφθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ῑψο", _, "%ε~ῑφθε";
    perfect_imperative_mid_3: _, _, "%ε~ῑφθων";
    perfect_imperative_pass_2: _, _, "%ε~ῑφθε";
    perfect_imperative_pass_3: "%ε~ῑφθω", "%ε~ῑφθων", "%ε~ῑφθων";
    pluperfect_mid_2: "ἐ%ε~ῐψο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_aor: "~ῑψαι", _, _;
    infinitive_perf: _, "%ε~ῑφθαι", _;
    participle_aor: "~ιψᾱς", "~ιψᾰμενος", _;
    ),
    // Κᾰτεχω: 3 words (μετεχω, κᾰτεχω, ἀντεχω). Like Δαμνημῐ, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("κᾰτεχω", 3, "~τεχω", like Δαμνημῐ;
    stem lemma: "~τεχ- like χρημᾰτῐζω";
    stem imperfect: "~τειχ- like ἐλπω";
    stem future_ind_act_1_sg: "~θεξ- like ποιεω";
    stem aorist_ind_act_1_sg: "~τεσχ- like ἀντεχω";
    stem aorist_subj_act_1_sg: "~τᾰσχ- like ἀναιρεω";
    stem perfect_ind_act_1_sg: "~τεσχηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~τεσχημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~τεσχη- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    stem pass_: "~πο~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~πε~- like ἐφῐστημῐ";
    stem aorist_ind_pass_1_sg: "~πε~ᾰθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~πο~- like ἐφῐστημῐ";
    stem pass: "~πο~ᾰθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~φε~- like ἐφῐστημῐ";
    stem perfect_ind_mid_1_sg: "~φε~ᾰμ- like ἀναιρεω";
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
    subj_mid_2: _, "~φῐ~ησθον", _;
    subj_mid_3: _, _, "~φῐ~ωνται";
    subj_pass_1: "~φῐ~ωμαι", _, "~φῐ~ωμεθᾰ";
    subj_pass_2: _, _, "~φῐ~ησθε";
    subj_pass_3: "~φῐ~ηται", _, _;
    opt_act_1: "~φῐ~αιην", _, "~φῐ~αιμεν|~φῐ~αιημεν";
    opt_act_2: "~φῐ~αιης", "~φῐ~αιτον|~φῐ~αιητον", "~φῐ~αιτε|~φῐ~αιητε";
    opt_act_3: "~φῐ~αιη", "~φῐ~αιτην|~φῐ~αιητην", "~φῐ~αιεν|~φῐ~αιησᾰν";
    opt_mid_1: "~φῐ~αιμην", _, "~φῐ~αιμεθᾰ";
    opt_mid_2: "~φῐ~αιο", "~φῐ~αισθον", _;
    opt_mid_3: "~φῐ~αιτο", "~φῐ~αισθην", "~φῐ~αιντο";
    opt_pass_2: _, _, "~φῐ~αισθε";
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
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Δρᾰσσομαι: 3 words (πλῐσσομαι, δρᾰσσομαι, μῠσσομαι). Like Εἰμῐ, except in 60 cells: ind_act_1 sg, ind_act_3 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ….
    conjugation!("δρᾰσσομαι", 3, "~σσομαι", like Εἰμῐ;
    stem future_ind_act_1_sg: "~ξ- like φειδομαι";
    stem aorist_ind_act_1_sg: "~ξ- like ἑπομαι";
    stem aorist_subj_act_1_sg: "~ξ- like ἑπομαι";
    stem perfect_ind_mid_1_sg: "~γμ- like ποιεω";
    ind_act_1: "~σσομαι", _, _;
    ind_act_3: derived, _, _;
    ind_mid_1: "~σσομαι", _, "~σσομεθᾰ";
    ind_mid_2: "~σσῃ|~σσει", "~σσεσθον", _;
    subj_mid_1: "~σσωμαι", _, _;
    subj_mid_2: "~σσῃ", "~σσησθον", _;
    subj_mid_3: _, _, "~σσωνται";
    opt_mid_1: "~σσοιμην", _, "~σσοιμεθᾰ";
    opt_mid_2: "~σσοιο", "~σσοισθον", _;
    opt_mid_3: "~σσοιτο", "~σσοισθην", "~σσοιντο";
    present_imperative_mid_2: "~σσου", _, "~σσεσθε";
    present_imperative_mid_3: _, _, "~σσεσθων";
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    imperfect_mid_1: "ἐ~σσομην", _, "ἐ~σσομεθᾰ";
    imperfect_mid_2: "ἐ~σσου", "ἐ~σσεσθον", _;
    imperfect_mid_3: "ἐ~σσετο", _, "ἐ~σσοντο";
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "%ε~χθον", _;
    perfect_ind_mid_3: "%ε~κται", _, "%ε~χᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "%ε~ξαι", _, "%ε~χθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "%ε~ξο", _, "%ε~χθε";
    perfect_imperative_mid_3: _, _, "%ε~χθων";
    perfect_imperative_pass_2: _, _, "%ε~χθε";
    perfect_imperative_pass_3: "%ε~χθω", "%ε~χθων", "%ε~χθων";
    infinitive_perf: _, "%ε~χθαι", _;
    ),
    // Προορῐζω: 3 words (ἀφορῐζω, προορῐζω, ἑορτᾰζω). Like Πεμπω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("προορῐζω", 3, "~ο~ζω", like Πεμπω;
    stem lemma: "~ο~ζ- like χρημᾰτῐζω";
    stem imperfect: "~ω~ζ- like ἐλπω";
    stem future_ind_act_1_sg: "~ο~- like χρημᾰτῐζω";
    stem pass_: "~ο~σθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ω~σ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ω~σθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ο~σ- like ποιεω";
    stem pass: "~ο~σθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ω~κ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ω~σμ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ω~- like ἀφορῐζω";
    stem pluperfect_act: "~ω~κ- like ἀφορῐζω";
    stem pluperfect: "~ω~- like ἀφορῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Φῡρω: 3 words (σῡρω, τῡφω, φῡρω). Like Ἰαινω, except in 55 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φῡρω", 3, "~ῡ~ω", like Ἰαινω;
    stem lemma: "~ῡ~- like χρημᾰτῐζω";
    stem imperfect: "~ῡ~- like βουλευω";
    stem future_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ῠ~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ῠ~θητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠ~σ- like ἐχω";
    stem pass: "~ῠ~θ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~ῠ~μ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~ῠ~- like φαινω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Θῡμῐαω: 3 words (ἐαω, θῡμῐαω, φωραω). Like Πειρᾰω, except in 44 cells: future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, future_ind_mid_3 du, ….
    conjugation!("θῡμῐαω", 3, "~αω", like Πειρᾰω;
    stem future_ind_act_1_sg: "~ᾱσ- like φειδομαι";
    stem pass_: "~ᾱθησ- like ἐχω";
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_ind_mid_3: _, derived, _;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
    perfect_subj_act_3: _, derived, _;
    perfect_subj_mid_3: _, _, "%ε~ᾱμένοι ὦσῐ|%ε~ᾱμένοι ὦσῐν";
    perfect_subj_pass_1: derived, _, _;
    perfect_opt_act_1: _, _, derived;
    perfect_opt_act_2: derived, derived, derived;
    perfect_opt_act_3: derived, derived, derived;
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    pluperfect_mid_1: derived, _, _;
    pluperfect_mid_2: derived, derived, _;
    pluperfect_mid_3: derived, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Τρωγλοδῠτεω: 3 words (σῠνδεω, σῠμμᾰχεω, τρωγλοδῠτεω). Like Πεμπω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τρωγλοδῠτεω", 3, "~ῠ~εω", like Πεμπω;
    stem lemma: "~υ~- like προκᾰλεω";
    stem imperfect: "~υ~- like ποιεω";
    stem future_ind_act_1_sg: "~υ~ησ- like ἐχω";
    stem pass_: "~υ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~υ~ησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~υ~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~υ~ησ- like ἐχω";
    stem pass: "~υ~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~υ~ηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~υ~ημ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~υ~η- like βουλευω";
    stem pluperfect_act: "~υ~ηκειν- like ποιεω";
    stem pluperfect: "~υ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ῐκᾰλεω: 3 words (ῐκᾰλεω, σκᾰλεω, γκᾰλεω). Like Ἐκκᾰλεω, except in 54 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ῐκᾰλεω", 3, "~~ᾰ~εω", like Ἐκκᾰλεω;
    stem lemma: "~~ᾰ~- like προκᾰλεω";
    stem imperfect: "~ε~ᾰ~- like εὐλογεω";
    stem future_ind_act_1_sg: "~~ᾰ~εσ- like ἐχω";
    stem pass_: "~~~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ε~ᾰ~εσ- like ἐλπω";
    stem aorist_ind_pass_1_sg: "~ε~~ηθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~~ᾰ~εσ- like ἐχω";
    stem pass: "~~~ηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~~εκ~ηκ- like πεμπω";
    stem perfect_ind_mid_1_sg: "~~εκ~ημ- like ἐλπω";
    stem perfect_ind_mid_2_sg: "~~εκ~η- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Περιειμι: 3 words (ἐπειμι, περιειμι, πᾰρειμι). Like Σειμι, except in 30 cells: ind_act_1 pl, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, subj_act_1 sg, subj_act_1 pl, ….
    conjugation!("περιειμι", 3, "~ειμι", like Σειμι;
    stem future_ind_act_1_sg: "~εσ- like ἑπομαι";
    ind_act_1: _, _, "~εσμεν";
    ind_act_2: _, "~εστον", _;
    ind_act_3: "~εστι", _, "~εισι";
    subj_act_1: "~ω", _, "~ωμεν";
    subj_act_2: "~ῃς", "~ητον", _;
    subj_act_3: "~ῃ", _, "~ωσι";
    opt_act_1: "~ειην", _, "~ειμεν";
    opt_act_2: "~ειης", "~ειτον", _;
    opt_act_3: "~ειη", "~ειτην", "~ειησᾰν";
    present_imperative_act_2: "~ισθι", _, "~εστε";
    present_imperative_act_3: _, _, "~εστων";
    imperfect_act_1: "~η", _, "~ημεν";
    imperfect_act_2: "~ησθα", "~ηστον", "~ητε";
    imperfect_act_3: "~ην", _, "~ησαν";
    future_ind_mid_3: _, derived, _;
    infinitive_pres: "~ειναι", _, _;
    participle_pres: "~ων", _, _;
    ),
    // Ερεω: 3 words (εργεω, ερεω, ετεω). Like Εἰμῐ, except in 23 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ερεω", 3, "ε~εω", like Εἰμῐ;
    stem lemma: "~- like ερεω";
    stem future_ind_act_1_sg: "~ησ- like ἐρωτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    ),
    // Θρεομαι: 3 words (ὠνεομαι, θρεομαι, λογεομαι). Like Δηλεομαι, except in 64 cells: ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, ind_pass_2 du, ind_pass_3 du, ….
    conjugation!("θρεομαι", 3, "~εομαι", like Δηλεομαι;
    stem lemma: "~ε- like βουλομαι";
    stem imperfect: "~ε- like βουλομαι";
    stem future_ind_act_1_sg: "~ησ- like ἑπομαι";
    stem pass: "~ηθ- like ὠνεομαι";
    stem perfect_ind_mid_1_sg: "~ημ- like ἐχω";
    stem perfect_ind_mid_2_sg: "~η- like ποιεω";
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, _;
    ind_pass_3: _, derived, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, _;
    subj_pass_2: _, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_mid_2: _, derived, _;
    present_imperative_pass_2: derived, derived, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_1: _, _, "ἐ~ησωμεθᾰ";
    aorist_subj_mid_2: "ἐ~ησῃ", "ἐ~ησησθον", _;
    aorist_opt_mid_1: "ἐ~ησαιμην", _, _;
    aorist_imperative_mid_2: "ἐ~ησαι", "ἐ~ησᾰσθον", _;
    aorist_imperative_mid_3: _, _, "ἐ~ησᾰσθων";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    pluperfect_pass_2: derived, _, _;
    future_perfect_ind_pass_1: derived, _, _;
    infinitive_perf: _, _, derived;
    participle_aor: _, "ἐ~ησᾰμενος", _;
    ),
    // Κηρῡσσω: 3 words (πῠρεσσω, κηρῡσσω, ἀλλᾰσσω). Like Τᾰσσω, except in 24 cells: imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, perfect_ind_mid_3 pl, ….
    conjugation!("κηρῡσσω", 3, "~σσω", like Τᾰσσω;
    stem imperfect: "~σσ- like βουλευω";
    stem perfect_ind_act_1_sg: "~χ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~γμ- like ποιεω";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    perfect_ind_mid_3: _, _, "%ε~χᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    pluperfect_mid_3: _, _, "ἐ%ε~χᾰτο";
    ),
    // Φᾰρμᾰσσω: 2 words (τᾰρᾰσσω, θωρησσω). Like Τᾰσσω, except in 45 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φᾰρμᾰσσω", 2, "~σσω", like Τᾰσσω;
    stem lemma: "~σσ- like βᾰπτῐζω";
    stem future_ind_act_1_sg: "~ξ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ξ- like προκᾰτᾰλᾰμβᾰνω";
    stem aorist_subj_act_1_sg: "~ξ- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_act_3: _, _, derived;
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
    // Πλᾰναω: 2 words (δαμναω, πλᾰναω). Like Δαμνημῐ, except in 97 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("πλᾰναω", 2, "~ναω", like Δαμνημῐ;
    stem imperfect: "~ν- like φοιτᾰω";
    stem future_ind_act_1_sg: "~γησ- like ἑπομαι";
    stem aorist_ind_act_1_sg: "~νησ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~νηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~νησ- like ἐχω";
    stem pass: "~νηθ- like ἐχω";
    stem perfect_ind_act_1_sg: "~νηκ- like ἐχω";
    stem perfect_ind_mid_1_sg: "~νημ- like ἐχω";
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
    subj_mid_2: _, "~νᾱσθον", _;
    subj_mid_3: _, _, "~νωνται";
    subj_pass_1: "~νωμαι", _, "~νωμεθᾰ";
    subj_pass_2: _, _, "~νᾱσθε";
    subj_pass_3: "~νᾱται", _, _;
    opt_act_1: "~νῳην", _, "~νῳμεν";
    opt_act_2: "~νῳης", "~νῳτον", _;
    opt_act_3: "~νῳη", "~νῳτην", _;
    opt_mid_1: "~νῳμην", _, "~νῳμεθᾰ";
    opt_mid_2: "~νῳο", "~νῳσθον", _;
    opt_mid_3: "~νῳτο", "~νῳσθην", "~νῳντο";
    opt_pass_2: _, _, "~νῳσθε";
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
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἐκφερω: 2 words (ἐκφερω, εκφευγω). Like Κορινθιαζομαι, except in 26 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, ….
    conjugation!("ἐκφερω", 2, "~κ~ω", like Κορινθιαζομαι;
    stem lemma: "~κ~- like βᾰπτῐζω";
    stem imperfect: "~ξε~- like ἀειρω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    ),
    // Ἐφᾰγον: 2 words (ἐφᾰγον, ἐπορον). Like Εἰμῐ, except in 24 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, ….
    conjugation!("ἐφᾰγον", 2, "ἐ~ον", like Εἰμῐ;
    ind_act_1: "ἐ~ον", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    aorist_ind_act_1: "ἐ~ον", _, "ἐ~ομεν";
    aorist_ind_act_2: "ἐ~ες", "ἐ~ετον", _;
    aorist_ind_act_3: "ἐ~ε", _, "ἐ~ον";
    aorist_subj_act_1: "~ω", _, _;
    aorist_subj_act_2: _, _, "~ητε";
    aorist_subj_act_3: "~ῃ", "~ητον", _;
    aorist_opt_act_1: "~οιμῐ", _, "~οιμεν";
    aorist_opt_act_2: "~οις", _, _;
    aorist_opt_act_3: "~οι", _, "~οιεν";
    aorist_imperative_act_2: "~ε", _, "~ετε";
    aorist_imperative_act_3: _, _, "~οντων";
    infinitive_aor: "~ειν", _, _;
    participle_aor: "~ων", _, _;
    ),
    // Εἰδον: 2 words (εἰπον, εἰδον). Like Ἐφᾰγον, except in 5 cells: ind_act_1 sg, future_ind_act_3 du, future_ind_mid_3 du, aorist_subj_mid_2 sg, aorist_subj_mid_3 du.
    conjugation!("εἰδον", 2, "ε~ον", like Ἐφᾰγον;
    stem future_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~- like εἰδον";
    stem aorist_subj_act_1_sg: "~- like ἀναιρεω";
    ind_act_1: "ε~ον", _, _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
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
    subj_mid_3: _, _, "~νῠωνται";
    subj_pass_1: _, _, "~νῠωμεθᾰ";
    subj_pass_2: "~νῠῃ", _, "~νῠησθε";
    subj_pass_3: "~νῠηται", _, _;
    opt_mid_1: "~νῠοιμην", _, "~νῠοιμεθᾰ";
    opt_mid_2: "~νῠοιο", "~νῠοισθον", _;
    opt_mid_3: "~νῠοιτο", "~νῠοισθην", "~νῠοιντο";
    opt_pass_2: _, _, "~νῠοισθε";
    present_imperative_mid_2: "~νῠσο", _, "~νῠσθε";
    present_imperative_mid_3: _, _, "~νῠσθων";
    present_imperative_pass_2: _, _, "~νῠσθε";
    present_imperative_pass_3: "~νῠσθω", "~νῠσθων", "~νῠσθων";
    infinitive_pres: _, _, "~νῠσθαι";
    participle_pres: _, _, "~νῠμενος";
    ),
    // Ξυμπολεμεω: 2 words (συμπολεμεω, ξυμπολεμεω). Like Γκειμαι, except in 57 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_act_3 du, ….
    conjugation!("ξυμπολεμεω", 2, "~υμ~εω", like Γκειμαι;
    stem lemma: "~ῠμ~- like ξυνναυμᾰχεω";
    stem imperfect: "~ῠνε~- like ξυνναυμᾰχεω";
    stem future_ind_act_1_sg: "~ῠμ~ησ- like ποιεω";
    stem pass_: "~ῠμ~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ῠνε~ησ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ῠνε~ηθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ῠμ~ησ- like ποιεω";
    stem pass: "~ῠμ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠμ%ε~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ῠμ%ε~ημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ῠμ%ε~η- like ἀναιρεω";
    ind_act_3: _, derived, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, derived, _;
    subj_act_3: _, derived, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_mid_3: _, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_mid_2: derived, _, derived;
    present_imperative_mid_3: _, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, derived, _;
    imperfect_mid_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Λαλαγεω: 2 words (καναχεω, λαλαγεω). Like Ἐκκᾰλεω, except in 72 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λαλαγεω", 2, "~α~α~εω", like Ἐκκᾰλεω;
    stem lemma: "~ᾰ~ᾰ~- like ποιεω";
    stem imperfect: "~ᾰ~ᾰ~- like ποιεω";
    stem future_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem pass_: "~ᾰ~ᾰ~ηθησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ᾰ~ᾰ~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ᾰ~ᾰ~ηθ- like ἐχω";
    stem pass: "~ᾰ~ᾰ~ηθ- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_act_1: derived, _, _;
    perfect_ind_act_3: _, derived, _;
    perfect_ind_mid_1: _, _, derived;
    perfect_ind_mid_2: _, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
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
    perfect_imperative_act_2: derived, _, derived;
    perfect_imperative_act_3: _, _, derived;
    perfect_imperative_mid_2: derived, _, derived;
    perfect_imperative_mid_3: _, _, derived;
    perfect_imperative_pass_2: _, _, derived;
    perfect_imperative_pass_3: derived, derived, derived;
    infinitive_perf: _, derived, _;
    participle_perf: _, _, derived;
    ),
    // Ξυνναυμᾰχεω: 2 words (συνναυμᾰχεω, ξυνναυμᾰχεω). Like Λαλαγεω, except in 80 cells: ind_act_3 du, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_3 du, ind_pass_2 du, ….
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
    subj_mid_2: _, derived, _;
    subj_mid_3: _, _, derived;
    subj_pass_1: derived, _, derived;
    subj_pass_2: _, _, derived;
    subj_pass_3: derived, _, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, _, derived;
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
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    future_opt_mid_1: derived, _, derived;
    future_opt_mid_2: derived, derived, derived;
    future_opt_mid_3: derived, _, derived;
    aorist_ind_mid_1: derived, _, _;
    aorist_ind_mid_2: derived, derived, _;
    aorist_ind_pass_2: _, derived, _;
    aorist_subj_mid_1: _, _, derived;
    aorist_subj_mid_2: _, derived, _;
    aorist_subj_pass_3: derived, derived, derived;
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
    // Επῐλῡω: 2 words (επῐβουλευω, επῐλῡω). Like Πεμπω, except in 64 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("επῐλῡω", 2, "ε~ῐ~ω", like Πεμπω;
    stem lemma: "~ῐ~- like επῐλῡω";
    stem imperfect: "~ε~- like ἐχω";
    stem future_ind_act_1_sg: "~ῐ~σ- like ἐρωτᾰω";
    stem pass_: "~ῐ~θησ- like ἐρωτᾰω";
    stem aorist_ind_act_1_sg: "~ε~σ- like ἐχω";
    stem aorist_ind_pass_1_sg: "~ε~θητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῐ~σ- like ἐρωτᾰω";
    stem pass: "~ῐ~θ- like ὠνεομαι";
    stem perfect_ind_act_1_sg: "~ῐ%ε~κ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ῐ%ε~μ- like στηρῐζω";
    stem pluperfect: "~ε%ε~- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "ἐ~ῐ%ε~σθον", _;
    perfect_ind_mid_3: "ἐ~ῐ%ε~ται", _, "ἐ~ῐ%ε~νται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἐ~ῐ%ε~σαι", _, "ἐ~ῐ%ε~σθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἐ~ῐ%ε~σο", _, "ἐ~ῐ%ε~σθε";
    perfect_imperative_mid_3: _, _, "ἐ~ῐ%ε~σθων";
    perfect_imperative_pass_2: _, _, "ἐ~ῐ%ε~σθε";
    perfect_imperative_pass_3: "ἐ~ῐ%ε~σθω", "ἐ~ῐ%ε~σθων", "ἐ~ῐ%ε~σθων";
    pluperfect_act_1: "ἐ~ε%ε~κειν", _, _;
    pluperfect_mid_2: "ἐ~ε%ε~σο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ἐ~ῐ%ε~σθαι", _;
    ),
    // Στερεω: 1 word (στερεω). Like Σκοπεω, except in 55 cells: future_ind_act_3 du, future_ind_mid_3 du, future_ind_pass_2 sg, aorist_subj_act_3 pl, aorist_subj_mid_2 sg, aorist_subj_mid_3 du, ….
    conjugation!("στερεω", 1, "~εω", like Σκοπεω;
    stem future_ind_act_1_sg: "~- like φαινω";
    stem pass_: "~ησ- like ἐχω";
    stem aorist_ind_act_1_sg: "~ησ- like ἐχω";
    stem aorist_subj_act_1_sg: "~ησ- like ἐχω";
    stem perfect_ind_act_1_sg: "~ηκ- like στηρῐζω";
    stem perfect_ind_mid_1_sg: "~ημ- like στηρῐζω";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_2: derived, _, _;
    aorist_subj_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_3: _, _, derived;
    aorist_opt_pass_1: _, _, derived;
    aorist_opt_pass_2: _, derived, derived;
    aorist_opt_pass_3: _, derived, derived;
    perfect_ind_act_3: derived, _, derived;
    perfect_ind_pass_1: _, _, derived;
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
    // Ὀτρῡνω: 1 word (ὀτρῡνω). Like Δαμνημῐ, except in 71 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ὀτρῡνω", 1, "ὀ~ω", like Δαμνημῐ;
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
    subj_mid_2: _, "ὀ~ησθον", _;
    subj_mid_3: _, _, "ὀ~ωνται";
    subj_pass_1: "ὀ~ωμαι", _, "ὀ~ωμεθᾰ";
    subj_pass_2: _, _, "ὀ~ησθε";
    subj_pass_3: "ὀ~ηται", _, _;
    opt_act_1: "ὀ~οιμῐ", _, "ὀ~οιμεν";
    opt_act_2: "ὀ~οις", "ὀ~οιτον", _;
    opt_act_3: "ὀ~οι", "ὀ~οιτην", _;
    opt_mid_1: "ὀ~οιμην", _, "ὀ~οιμεθᾰ";
    opt_mid_2: "ὀ~οιο", "ὀ~οισθον", _;
    opt_mid_3: "ὀ~οιτο", "ὀ~οισθην", "ὀ~οιντο";
    opt_pass_2: _, _, "ὀ~οισθε";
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
    // Ἡκω: 1 word (τεθνηκω). Like Δῐωκω, except in 97 cells: ind_act_3 du, ind_mid_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, ind_pass_2 du, ….
    conjugation!("ἡκω", 1, "~κω", like Δῐωκω;
    stem lemma: "~κ- like ἡκω";
    stem imperfect: "~κ- like ἡκω";
    stem future_ind_act_1_sg: "~ξ- like ἡκω";
    stem aorist_ind_act_1_sg: "~ξ- like ἡκω";
    stem aorist_subj_act_1_sg: "~ξ- like ἡκω";
    stem perfect_ind_act_1_sg: "~κ- like πεμπω";
    stem pluperfect_act: "~κε- like ἡκω";
    ind_act_3: _, derived, _;
    ind_mid_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, derived, derived;
    ind_pass_3: derived, derived, derived;
    subj_act_3: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_1: derived, _, derived;
    subj_pass_2: derived, derived, derived;
    subj_pass_3: derived, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, derived;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, derived;
    present_imperative_mid_2: _, derived, derived;
    present_imperative_mid_3: _, _, derived;
    present_imperative_pass_2: derived, derived, derived;
    present_imperative_pass_3: derived, derived, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, derived;
    imperfect_pass_3: derived, derived, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    future_ind_pass_1: derived, _, _;
    future_ind_pass_3: _, derived, _;
    aorist_subj_act_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_imperative_mid_3: _, _, derived;
    perfect_ind_mid_1: _, _, derived;
    perfect_ind_mid_2: _, derived, _;
    perfect_ind_mid_3: derived, _, derived;
    perfect_ind_pass_1: derived, _, _;
    perfect_ind_pass_2: derived, _, derived;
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
    infinitive_pres: _, _, derived;
    infinitive_perf: _, derived, _;
    participle_pres: _, _, derived;
    participle_perf: _, _, derived;
    ),
    // Αἰσθᾰνομαι: 1 word (αἰσθᾰνομαι). Like Μᾰρνᾰμαι, except in 138 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("αἰσθᾰνομαι", 1, "αἰ~ᾰνομαι", like Μᾰρνᾰμαι;
    stem pass: "~ηθ- like αἰσθᾰνομαι";
    ind_act_1: "αἰ~ᾰνομαι", _, _;
    ind_mid_1: "αἰ~ανομαι", _, "αἰ~ανομεθᾰ";
    ind_mid_2: "αἰ~ανῃ|αἰ~ανει", "αἰ~ανεσθον", _;
    ind_pass_2: _, _, "αἰ~ανεσθε";
    ind_pass_3: "αἰ~ανεται", _, "αἰ~ανονται";
    subj_mid_1: "αἰ~ανωμαι", _, _;
    subj_mid_2: "αἰ~ανῃ", "αἰ~ανησθον", _;
    subj_mid_3: _, _, "αἰ~ανωνται";
    subj_pass_1: _, _, "αἰ~ανωμεθᾰ";
    subj_pass_2: "αἰ~ανῃ", _, "αἰ~ανησθε";
    subj_pass_3: "αἰ~ανηται", _, _;
    opt_mid_1: "αἰ~ανοιμην", _, "αἰ~ανοιμεθᾰ";
    opt_mid_2: "αἰ~ανοιο", "αἰ~ανοισθον", _;
    opt_mid_3: "αἰ~ανοιτο", "αἰ~ανοισθην", "αἰ~ανοιντο";
    opt_pass_2: _, _, "αἰ~ανοισθε";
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
    future_opt_mid_2: "αἰ~ησοιο", "αἰ~ησοισθον", "αἰ~ησοισθε";
    future_opt_mid_3: "αἰ~ησοιτο", _, "αἰ~ησοιντο";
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
    perfect_ind_mid_1: _, _, "ᾐ~ημεθᾰ";
    perfect_ind_mid_2: _, "ᾐ~ησθον", _;
    perfect_ind_mid_3: "ᾐ~ηται", _, "ᾐ~ηνται";
    perfect_ind_pass_1: "ᾐ~ημαι", _, _;
    perfect_ind_pass_2: "ᾐ~ησαι", _, "ᾐ~ησθε";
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
    // Τρυπαω: 1 word (τρυπαω). Like Ἐκφερω, except in 57 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("τρυπαω", 1, "~υ~αω", like Ἐκφερω;
    stem lemma: "~ῡ~- like φοιτᾰω";
    stem imperfect: "~ῡ~- like φοιτᾰω";
    stem aorist_ind_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῡ~ησ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῡ~ηκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ῡ~ημ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~ῡ~η- like βουλευω";
    stem pluperfect_act: "~ῡ~ηκ- like χρημᾰτῐζω";
    stem pluperfect: "~ῡ~η- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Μειδᾰω: 1 word (μειδᾰω). Like Εἰμῐ, except in 3 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du.
    conjugation!("μειδᾰω", 1, "~ᾰω", like Εἰμῐ;
    stem lemma: "~ι- like μειδᾰω";
    stem imperfect: "~ι- like μειδᾰω";
    stem aorist_ind_act_1_sg: "~ιᾱσ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ιᾱσ- like ξυνναυμᾰχεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    ),
    // Σῠμμᾰχομαι: 1 word (σῠμμᾰχομαι). Like Κορινθιαζομαι, except in 35 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("σῠμμᾰχομαι", 1, "~ῠμ~ομαι", like Κορινθιαζομαι;
    stem future_ind_act_1_sg: "~υμ~- like σῠμμᾰχομαι";
    stem aorist_ind_act_1_sg: "~υνε~εσ- like μηκᾰομαι";
    stem aorist_subj_act_1_sg: "~υμ~εσ- like ἑπομαι";
    ind_act_1: "~ῠμ~ομαι", _, _;
    ind_mid_1: "~υμ~ομαι", _, "~υμ~ομεθᾰ";
    ind_mid_2: "~υμ~ῃ|~υμ~ει", "~υμ~εσθον", _;
    ind_pass_2: _, _, "~υμ~εσθε";
    ind_pass_3: "~υμ~εται", _, "~υμ~ονται";
    subj_mid_1: "~υμ~ωμαι", _, _;
    subj_mid_2: "~υμ~ῃ", "~υμ~ησθον", _;
    subj_mid_3: _, _, "~υμ~ωνται";
    subj_pass_1: _, _, "~υμ~ωμεθᾰ";
    subj_pass_2: "~υμ~ῃ", _, "~υμ~ησθε";
    subj_pass_3: "~υμ~ηται", _, _;
    opt_mid_1: "~υμ~οιμην", _, "~υμ~οιμεθᾰ";
    opt_mid_2: "~υμ~οιο", "~υμ~οισθον", _;
    opt_mid_3: "~υμ~οιτο", "~υμ~οισθην", "~υμ~οιντο";
    opt_pass_2: _, _, "~υμ~οισθε";
    present_imperative_mid_2: "~υμ~ου", _, "~υμ~εσθε";
    present_imperative_mid_3: _, _, "~υμ~εσθων";
    present_imperative_pass_2: _, _, "~υμ~εσθε";
    present_imperative_pass_3: "~υμ~εσθω", "~υμ~εσθων", "~υμ~εσθων";
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: _, _, "~υμ~εσθαι";
    participle_pres: _, _, "~υμ~ομενος";
    ),
    // Κᾰθημαι: 1 word (κᾰθημαι). Like Γκειμαι, except in 33 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_mid_1 sg, ….
    conjugation!("κᾰθημαι", 1, "~ᾰ~μαι", like Γκειμαι;
    stem perfect_ind_mid_2_sg: "~α~σο- like κᾰθημαι";
    stem pluperfect: "~α~- like κᾰθημαι";
    ind_act_1: "~ᾰ~μαι", _, _;
    ind_mid_1: derived, _, derived;
    ind_mid_2: derived, derived, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, derived, _;
    subj_mid_3: _, _, derived;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    present_imperative_mid_2: derived, _, derived;
    present_imperative_mid_3: _, _, derived;
    imperfect_mid_1: derived, _, derived;
    imperfect_mid_2: derived, derived, _;
    imperfect_mid_3: derived, _, derived;
    pluperfect_pass_1: derived, _, derived;
    pluperfect_pass_2: derived, derived, derived;
    pluperfect_pass_3: derived, derived, derived;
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
    // Ἠλθον: 1 word (ἠλθον). Like Ἐφᾰγον, except in 22 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 sg, aorist_ind_act_2 du, aorist_ind_act_3 sg, ….
    conjugation!("ἠλθον", 1, "ἠ~ον", like Ἐφᾰγον;
    ind_act_1: "ἠ~ον", _, _;
    aorist_ind_act_1: "ἠ~ον", _, "ἠ~ομεν";
    aorist_ind_act_2: "ἠ~ες", "ἠ~ετον", _;
    aorist_ind_act_3: "ἠ~ε|ἠ~εν", _, "ἠ~ον";
    aorist_subj_act_1: "ἐ~ω", _, _;
    aorist_subj_act_2: _, _, "ἐ~ητε";
    aorist_subj_act_3: "ἐ~ῃ", "ἐ~ητον", "ἐ~ωσῐ|ἐ~ωσῐν";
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
    stem aorist_ind_act_1_sg: "~- like ἐξικνεομαι";
    stem aorist_subj_act_1_sg: "~- like ἐξικνεομαι";
    ind_act_1: "~νυμαι", _, _;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Ἐπεφνον: 1 word (ἐπεφνον). Like Ἐφᾰγον, except in 31 cells: ind_act_1 sg, perfect_ind_mid_2 du, perfect_ind_mid_3 sg, perfect_ind_mid_3 pl, perfect_ind_pass_1 pl, perfect_ind_pass_2 sg, ….
    conjugation!("ἐπεφνον", 1, "ἐ~νον", like Ἐφᾰγον;
    stem pass_: "~ησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ν- like ἐπεφνον";
    stem aorist_subj_act_1_sg: "~ν- like ἐπερχομαι";
    stem perfect_ind_mid_1_sg: "~αμ- like ἀναιρεω";
    ind_act_1: "ἐ~νον", _, _;
    perfect_ind_mid_2: _, "~ασθον", _;
    perfect_ind_mid_3: "~αται", _, "~ανται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "~ασαι", _, "~ασθε";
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
    // Περνημῐ: 1 word (περνημῐ). Like Εἰμῐ, except in 28 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, future_ind_act_1 sg, future_ind_act_1 pl, ….
    conjugation!("περνημῐ", 1, "~νημῐ", like Εἰμῐ;
    stem pass_: "~ᾰθησ- like ποιεω";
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
    future_opt_act_2: "~ᾰσοις", "~ᾰσοιτον", "~ᾰσοιτε";
    future_opt_act_3: "~ᾰσοι", "~ᾰσοιτην", "~ᾰσοιεν";
    future_opt_mid_1: "~ᾰσοιμην", _, "~ᾰσοιμεθᾰ";
    future_opt_mid_2: "~ᾰσοιο", "~ᾰσοισθον", "~ᾰσοισθε";
    future_opt_mid_3: "~ᾰσοιτο", _, "~ᾰσοιντο";
    infinitive_fut: "~ᾰᾱν|~ᾱμεν|~ᾱμεναι|~ᾰσμεν|~ᾰσμεναι", _, _;
    ),
    // Ἀρῐθμεω: 1 word (ἀρῐθμεω). Like Πεμπω, except in 69 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἀρῐθμεω", 1, "ἀ~ῐ~εω", like Πεμπω;
    stem lemma: "~ι~- like ἀρῐθμεω";
    stem future_ind_act_1_sg: "~ι~ησ- like ᾰβοαω";
    stem pass_: "~ι~ηθησ- like ᾰποκρῑνομαι";
    stem aorist_ind_act_1_sg: "~ι~ησ- like ἀρῐθμεω";
    stem aorist_ind_pass_1_sg: "~ι~ηθητον- like ἐρωτᾰω";
    stem aorist_subj_act_1_sg: "~ι~ησ- like ᾰβοαω";
    stem pass: "~ι~ηθ- like ᾰποκρῑνομαι";
    stem perfect_ind_act_1_sg: "~ι~ηκ- like ἀρῐθμεω";
    stem perfect_ind_mid_2_sg: "~ι~η- like ἐρωτᾰω";
    stem pluperfect_act: "~ι~ηκ- like ἀρῐθμεω";
    stem pluperfect: "~ι~η- like ἐρωτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: "ἠ~ι~ουν", _, _;
    imperfect_act_2: "ἠ~ι~εις", "ἠ~ι~ειτον", "ἠ~ι~ειτε";
    imperfect_act_3: "ἠ~ι~ει", _, "ἠ~ι~ουν";
    imperfect_mid_1: "ἠ~ι~ουμην", _, "ἠ~ι~ουμεθᾰ";
    imperfect_mid_2: "ἠ~ι~ου", _, _;
    imperfect_mid_3: "ἠ~ι~ειτο", _, "ἠ~ι~ουντο";
    imperfect_pass_2: _, "ἠ~ι~εισθον", "ἠ~ι~εισθε";
    imperfect_pass_3: _, "ἠ~ι~εισθην", _;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: _, _, "ἠ~ι~ημεθᾰ";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: "ἠ~ι~ημαι", _, _;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_1: _, _, "ἠ~ι~ημένοι ὦμεν";
    perfect_subj_mid_2: "ἠ~ι~ημένος ᾖς", "ἠ~ι~ημένω ἦτον", "ἠ~ι~ημένοι ἦτε";
    perfect_subj_mid_3: "ἠ~ι~ημένος ᾖ", _, "ἠ~ι~ημένοι ὦσῐ|ἠ~ι~ημένοι ὦσῐν";
    perfect_subj_pass_1: "ἠ~ι~ημένος ὦ", _, _;
    perfect_opt_mid_1: "ἠ~ι~ημένος εἴην", _, "ἠ~ι~ημένοι εἴημεν";
    perfect_opt_mid_2: "ἠ~ι~ημένος εἴης", "ἠ~ι~ημένω εἴητον", "ἠ~ι~ημένοι εἴητε";
    perfect_opt_mid_3: "ἠ~ι~ημένος εἴη", "ἠ~ι~ημένω εἰήτην", "ἠ~ι~ημένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: derived, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, _, derived;
    participle_perf: _, _, "ἠ~ι~ημενος";
    ),
    // Μηχᾰνορρᾰφεω: 1 word (μηχᾰνορρᾰφεω). Like Ξυνναυμᾰχεω, except in 62 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("μηχᾰνορρᾰφεω", 1, "~ᾰ~ᾰ~εω", like Ξυνναυμᾰχεω;
    stem lemma: "~α~α~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: derived, _, derived;
    imperfect_act_2: derived, derived, derived;
    imperfect_act_3: derived, _, derived;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Δειμᾰτοω: 1 word (δειμᾰτοω). Like Λοιπογρᾰφεω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("δειμᾰτοω", 1, "~ᾰ~οω", like Λοιπογρᾰφεω;
    stem lemma: "~α~- like γῡροω";
    stem imperfect: "~α~ου- like γῡροω";
    stem future_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass_: "~α~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~α~ωσ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~α~ωθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~α~ωσ- like ποιεω";
    stem pass: "~α~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~α~ωκ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~α~ωμ- like ποιεω";
    stem perfect_ind_mid_2_sg: "~α~ω- like βουλευω";
    stem pluperfect_act: "~α~ωκ- like χρημᾰτῐζω";
    stem pluperfect: "~α~ω- like ποιεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Κορυσσω: 1 word (κορυσσω). Like Ἐφᾰγον, except in 20 cells: ind_act_1 sg, imperfect_pass_1 sg, imperfect_pass_1 pl, imperfect_pass_2 sg, imperfect_pass_3 sg, imperfect_pass_3 pl, ….
    conjugation!("κορυσσω", 1, "~υσσω", like Ἐφᾰγον;
    stem imperfect: "~ῠσσ- like ἐλπω";
    stem aorist_ind_act_1_sg: "~ῠσσ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠσσ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~υθμ- like κορυσσω";
    ind_act_1: "~υσσω", _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_pass_2: "%ε~ῠσαι", "%ε~ῠσθον", "%ε~ῠσθε";
    perfect_ind_pass_3: "%ε~ῠσται", "%ε~ῠσθον", "%ε~ῠθᾰται";
    perfect_imperative_pass_2: "%ε~ῠσο", "%ε~ῠσθον", "%ε~ῠσθε";
    perfect_imperative_pass_3: "%ε~ῠσθω", "%ε~ῠσθων", "%ε~ῠσθων";
    ),
    // Κεκᾰδον: 1 word (κεκᾰδον). Like Κᾰθημαι, except in 16 cells: ind_act_1 sg, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, ….
    conjugation!("κεκᾰδον", 1, "~ᾰ~ον", like Κᾰθημαι;
    stem aorist_ind_act_1_sg: "~ᾰ~- like ἀντεχω";
    stem aorist_subj_act_1_sg: "~ᾰ~- like κεκᾰδον";
    ind_act_1: "~ᾰ~ον", _, _;
    future_ind_act_1: "~α~ησω", _, "~α~ησομεν";
    future_ind_act_2: "~α~ησεις", "~α~ησετον", _;
    future_ind_act_3: _, _, "~α~ησουσῐ|~α~ησουσῐν";
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Χᾰριζω: 1 word (χᾰριζω). Like Ἐφᾰγον, except in 2 cells: ind_act_1 sg, future_ind_act_3 du.
    conjugation!("χᾰριζω", 1, "~ιζω", like Ἐφᾰγον;
    stem future_ind_act_1_sg: "~ῐ- like χᾰριζω";
    stem aorist_ind_act_1_sg: "~ῐσ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ῐσ- like ξυνναυμᾰχεω";
    ind_act_1: "~ιζω", _, _;
    future_ind_act_3: _, derived, _;
    ),
    // Τελεθω: 1 word (τελεθω). Like Εἰμῐ, except in 5 cells: ind_act_3 du, subj_mid_3 du, present_imperative_act_2 du, imperfect_act_1 sg, imperfect_act_3 sg.
    conjugation!("τελεθω", 1, "~ω", like Εἰμῐ;
    stem lemma: "~εσκ- like τελεθω";
    ind_act_3: _, derived, _;
    subj_mid_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    ),
    // Φθιω: 1 word (φθιω). Like Δαμνημῐ, except in 102 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("φθιω", 1, "~ιω", like Δαμνημῐ;
    stem lemma: "~ῐν- like χρημᾰτῐζω";
    stem imperfect: "~ῐν- like βουλευω";
    stem aorist_ind_act_1_sg: "~- like φθιω";
    stem aorist_ind_pass_1_sg: "~ῐθητον- like ποιεω";
    stem pass: "~ῐθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῐνηκ- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    subj_mid_3: _, _, "οἰ~ωνται";
    subj_pass_1: _, _, "οἰ~ωμεθᾰ";
    subj_pass_2: "οἰ~οι", _, "οἰ~ωσθε";
    subj_pass_3: "οἰ~ωται", _, _;
    opt_mid_1: "οἰ~οιμην", _, "οἰ~οιμεθᾰ";
    opt_mid_2: "οἰ~οιο", "οἰ~οισθον", _;
    opt_mid_3: "οἰ~οιτο", "οἰ~οισθην", "οἰ~οιντο";
    opt_pass_2: _, _, "οἰ~οισθε";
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
    // Συγκᾰκουργεω: 1 word (συγκᾰκουργεω). Like Ξυμπολεμεω, except in 61 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_act_2 du, subj_mid_2 sg, ….
    conjugation!("συγκᾰκουργεω", 1, "~υγ~εω", like Ξυμπολεμεω;
    stem lemma: "~ῠγ~- like ποιεω";
    stem imperfect: "~ῠνε~- like εὐλογεω";
    stem future_ind_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass_: "~ῠγ~ηθησ- like ποιεω";
    stem aorist_subj_act_1_sg: "~ῠγ~ησ- like ποιεω";
    stem pass: "~ῠγ~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ῠγ%ε~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ῠγ%ε~ημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ῠγ%ε~η- like λᾰγοθηρεω";
    stem pluperfect_act: "~ῠγ%ε~ηκ- like σκοπεω";
    stem pluperfect: "~ῠγ%ε~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_act_2: _, derived, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_act_1: _, _, derived;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἀποστατεω: 1 word (ἀποστατεω). Like Ξυνναυμᾰχεω, except in 38 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, ….
    conjugation!("ἀποστατεω", 1, "ἀ~ο~α~εω", like Ξυνναυμᾰχεω;
    stem lemma: "~ο~ᾰ~- like ἀποστατεω";
    stem imperfect: "~ε~ᾰ~- like ἀποστατεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    future_opt_act_1: derived, _, derived;
    future_opt_act_2: derived, derived, derived;
    future_opt_act_3: derived, derived, derived;
    aorist_ind_act_1: derived, _, derived;
    aorist_ind_act_2: derived, derived, _;
    aorist_ind_act_3: derived, _, derived;
    aorist_subj_act_1: derived, _, _;
    aorist_subj_act_2: _, _, derived;
    aorist_subj_act_3: derived, derived, derived;
    aorist_opt_act_1: derived, _, derived;
    aorist_opt_act_2: derived, _, _;
    aorist_opt_act_3: derived, _, derived;
    aorist_imperative_act_2: derived, _, derived;
    aorist_imperative_act_3: _, _, derived;
    infinitive_fut: derived, _, _;
    infinitive_aor: derived, _, _;
    participle_aor: derived, _, _;
    ),
    // Γεγονοι: 1 word (γεγονοι). Like Κᾰθημαι, except in 35 cells: ind_act_1 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 pl, perfect_ind_pass_2 du, perfect_ind_pass_3 sg, perfect_ind_pass_3 du, ….
    conjugation!("γεγονοι", 1, "~ο~οι", like Κᾰθημαι;
    stem perfect_ind_act_1_sg: "~ο~- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ε~ημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ε~η- like ἀναιρεω";
    ind_act_1: "~ο~οι", _, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Γεγενησο: 1 word (γεγενησο). Like Εἰμῐ, except in 30 cells: ind_act_1 sg, ind_act_3 sg, imperfect_act_1 sg, imperfect_act_3 sg, perfect_ind_mid_3 du, perfect_ind_pass_1 pl, ….
    conjugation!("γεγενησο", 1, "~ενησο", like Εἰμῐ;
    stem perfect_ind_act_1_sg: "~ον- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ενημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ενη- like ἀναιρεω";
    ind_act_1: "~ενησο", _, _;
    ind_act_3: derived, _, _;
    imperfect_act_1: derived, _, _;
    imperfect_act_3: derived, _, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Τεθνηκωμεν: 1 word (τεθνηκωμεν). Like Θωᾰω with `μεν` after each pattern, except in 89 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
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
    subj_mid_2: derived, derived, _;
    subj_mid_3: _, _, derived;
    subj_pass_1: derived, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, _, derived;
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
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", _, "~ετε";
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
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", _, "~ετε";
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
    // Τεθνηκωσι: 1 word (τεθνηκωσι). Like Θωᾰω with `σι` after each pattern, except in 89 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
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
    subj_mid_2: derived, derived, _;
    subj_mid_3: _, _, derived;
    subj_pass_1: derived, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, _, derived;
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
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", _, "~ετε";
    perfect_imperative_act_3: _, _, "~οντων";
    infinitive_pres: derived, _, derived;
    participle_pres: derived, _, derived;
    ),
    // Τεθνηκωσιν: 1 word (τεθνηκωσιν). Like Θωᾰω with `σιν` after each pattern, except in 89 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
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
    subj_mid_2: derived, derived, _;
    subj_mid_3: _, _, derived;
    subj_pass_1: derived, _, derived;
    subj_pass_2: derived, _, derived;
    subj_pass_3: derived, _, _;
    opt_act_1: derived, _, derived;
    opt_act_2: derived, derived, _;
    opt_act_3: derived, derived, _;
    opt_mid_1: derived, _, derived;
    opt_mid_2: derived, derived, _;
    opt_mid_3: derived, derived, derived;
    opt_pass_2: _, _, derived;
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
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", _, "~ετε";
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
    perfect_ind_act_1: "~ᾰ", _, _;
    perfect_ind_act_3: "~ε|~εν", "~ᾰτον", "~ᾱσῐ|~ᾱσῐν";
    perfect_subj_act_3: _, "~ητον", "~ωσῐ|~ωσῐν";
    perfect_opt_act_1: "~οιμῐ|~οιην", _, "~οιμεν";
    perfect_opt_act_2: "~οις|~οιης", "~οιτον", "~οιτε";
    perfect_opt_act_3: "~οι|~οιη", "~οιτην", "~οιεν";
    perfect_imperative_act_2: "~ε", _, "~ετε";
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
    // Ἐπᾰνερχομαι: 1 word (ἐπᾰνερχομαι). Like Κορινθιαζομαι, except in 33 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ἐπᾰνερχομαι", 1, "~ᾰ~ρχομαι", like Κορινθιαζομαι;
    stem aorist_ind_act_1_sg: "~α~λθ- like ἐπερχομαι";
    stem aorist_subj_act_1_sg: "~α~λθ- like ἐπερχομαι";
    ind_act_1: "~ᾰ~ρχομαι", _, _;
    ind_mid_1: "~α~ρχομαι", _, "~α~ρχομεθᾰ";
    ind_mid_2: "~α~ρχῃ|~α~ρχει", "~α~ρχεσθον", _;
    ind_pass_2: _, _, "~α~ρχεσθε";
    ind_pass_3: "~α~ρχεται", _, "~α~ρχονται";
    subj_mid_1: "~α~ρχωμαι", _, _;
    subj_mid_2: "~α~ρχῃ", "~α~ρχησθον", _;
    subj_mid_3: _, _, "~α~ρχωνται";
    subj_pass_1: _, _, "~α~ρχωμεθᾰ";
    subj_pass_2: "~α~ρχῃ", _, "~α~ρχησθε";
    subj_pass_3: "~α~ρχηται", _, _;
    opt_mid_1: "~α~ρχοιμην", _, "~α~ρχοιμεθᾰ";
    opt_mid_2: "~α~ρχοιο", "~α~ρχοισθον", _;
    opt_mid_3: "~α~ρχοιτο", "~α~ρχοισθην", "~α~ρχοιντο";
    opt_pass_2: _, _, "~α~ρχοισθε";
    present_imperative_mid_2: "~α~ρχου", _, "~α~ρχεσθε";
    present_imperative_mid_3: _, _, "~α~ρχεσθων";
    present_imperative_pass_2: _, _, "~α~ρχεσθε";
    present_imperative_pass_3: "~α~ρχεσθω", "~α~ρχεσθων", "~α~ρχεσθων";
    infinitive_pres: _, _, "~α~ρχεσθαι";
    participle_pres: _, _, "~α~ρχομενος";
    ),
    // Κιδνᾰμαι: 1 word (κιδνᾰμαι). Like Κορινθιαζομαι, except in 33 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("κιδνᾰμαι", 1, "~ι~ᾰμαι", like Κορινθιαζομαι;
    ind_act_1: "~ι~ᾰμαι", _, _;
    ind_mid_1: "~ῐ~ᾰμαι", _, "~ῐ~ᾰμεθᾰ";
    ind_mid_2: "~ῐ~ᾰσαι", "~ῐ~ᾰσθον", _;
    ind_pass_2: _, _, "~ῐ~ᾰσθε";
    ind_pass_3: "~ῐ~ᾰται", _, "~ῐ~ᾰνται";
    opt_mid_1: "~ῐ~αιμην", _, "~ῐ~αιμεθᾰ";
    opt_mid_2: "~ῐ~αιο", "~ῐ~αισθον", _;
    opt_mid_3: "~ῐ~αιτο", "~ῐ~αισθην", "~ῐ~αιντο";
    opt_pass_2: _, _, "~ῐ~αισθε";
    present_imperative_mid_2: "~ῐ~ᾰσο|~ῐ~ω", _, "~ῐ~ᾰσθε";
    present_imperative_mid_3: _, _, "~ῐ~ᾰσθων";
    present_imperative_pass_2: _, _, "~ῐ~ᾰσθε";
    present_imperative_pass_3: "~ῐ~ᾰσθω", "~ῐ~ᾰσθων", "~ῐ~ᾰσθων";
    imperfect_mid_1: "ἐ~ῐ~ᾰμην", _, "ἐ~ῐ~ᾰμεθᾰ";
    imperfect_mid_2: "ἐ~ῐ~ᾰσο", "ἐ~ῐ~ᾰσθον", _;
    imperfect_mid_3: "ἐ~ῐ~ᾰτο", _, "ἐ~ῐ~ᾰντο";
    imperfect_pass_2: _, _, "ἐ~ῐ~ᾰσθε";
    imperfect_pass_3: _, "ἐ~ῐ~ᾰσθην", _;
    infinitive_pres: _, _, "~ῐ~ᾰσθαι";
    participle_pres: _, _, "~ῐ~ᾰμενος";
    ),
    // Κολυμβαω: 1 word (κολυμβαω). Like Κᾰθημαι, except in 12 cells: ind_act_3 du, subj_act_3 du, present_imperative_act_2 du, future_ind_act_3 du, pluperfect_mid_1 sg, pluperfect_mid_1 pl, ….
    conjugation!("κολυμβαω", 1, "~υ~αω", like Κᾰθημαι;
    stem lemma: "~ῠ~- like μειδᾰω";
    stem imperfect: "~ῠ~- like μειδᾰω";
    stem future_ind_act_1_sg: "~ῠ~ησ- like ξυνναυμᾰχεω";
    stem aorist_ind_act_1_sg: "~ῠ~ησ- like χᾰριζω";
    stem aorist_subj_act_1_sg: "~ῠ~ησ- like ξυνναυμᾰχεω";
    ind_act_3: _, derived, _;
    subj_act_3: _, derived, _;
    present_imperative_act_2: _, derived, _;
    future_ind_act_3: _, derived, _;
    pluperfect_mid_1: derived, _, derived;
    pluperfect_mid_2: derived, derived, derived;
    pluperfect_mid_3: derived, derived, derived;
    ),
    // Δῐκειν: 1 word (δῐκειν). Like Ἐφᾰγον, except in 1 cell: ind_act_1 sg.
    conjugation!("δῐκειν", 1, "~ειν", like Ἐφᾰγον;
    stem aorist_ind_act_1_sg: "~- like ἐπεφνον";
    stem aorist_subj_act_1_sg: "~- like ἐπερχομαι";
    ind_act_1: "~ειν", _, _;
    ),
    // Ὑπονοεω: 1 word (ὑπονοεω). Like Πεμπω, except in 77 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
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
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    aorist_ind_pass_2: _, "ῠ~ε~ηθητον", _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: _, _, "ῠ~ο%ε~ημεθᾰ";
    perfect_ind_mid_2: _, "ῠ~ο%ε~ησθον", _;
    perfect_ind_mid_3: "ῠ~ο%ε~ηται", _, "ῠ~ο%ε~ηνται";
    perfect_ind_pass_1: "ῠ~ο%ε~ημαι", _, _;
    perfect_ind_pass_2: "ῠ~ο%ε~ησαι", _, "ῠ~ο%ε~ησθε";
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
    pluperfect_mid_2: "ῠ~ε%ε~ησο", _, _;
    pluperfect_pass_1: derived, _, _;
    pluperfect_pass_2: _, derived, _;
    pluperfect_pass_3: derived, _, derived;
    infinitive_perf: _, "ῠ~ο%ε~ησθαι", _;
    participle_perf: _, _, "ῠ~ο%ε~ημενος";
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
    // Ἐξικνεομαι: 1 word (ἐξικνεομαι). Like Μᾰρνᾰμαι, except in 50 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ἐξικνεομαι", 1, "~ικνεομαι", like Μᾰρνᾰμαι;
    stem future_ind_act_1_sg: "~ῐξ- like φειδομαι";
    stem aorist_ind_act_1_sg: "~ῑκ- like ἐξικνεομαι";
    stem aorist_subj_act_1_sg: "~ῐκ- like ἐξικνεομαι";
    stem perfect_ind_mid_1_sg: "~ῑγμ- like ἐξικνεομαι";
    ind_act_1: "~ικνεομαι", _, _;
    ind_mid_1: "~ῐκνουμαι", _, "~ῐκνουμεθᾰ";
    ind_mid_2: "~ῐκνει|~ῐκνῃ", "~ῐκνεισθον", _;
    ind_pass_2: _, _, "~ῐκνεισθε";
    ind_pass_3: "~ῐκνειται", _, "~ῐκνουνται";
    subj_mid_1: "~ῐκνωμαι", _, _;
    subj_mid_2: "~ῐκνῃ", "~ῐκνησθον", _;
    subj_mid_3: _, _, "~ῐκνωνται";
    subj_pass_1: _, _, "~ῐκνωμεθᾰ";
    subj_pass_2: "~ῐκνῃ", _, "~ῐκνησθε";
    subj_pass_3: "~ῐκνηται", _, _;
    opt_mid_1: "~ῐκνοιμην", _, "~ῐκνοιμεθᾰ";
    opt_mid_2: "~ῐκνοιο", "~ῐκνοισθον", _;
    opt_mid_3: "~ῐκνοιτο", "~ῐκνοισθην", "~ῐκνοιντο";
    opt_pass_2: _, _, "~ῐκνοισθε";
    present_imperative_mid_2: "~ῐκνου", _, "~ῐκνεισθε";
    present_imperative_mid_3: _, _, "~ῐκνεισθων";
    present_imperative_pass_2: _, _, "~ῐκνεισθε";
    present_imperative_pass_3: "~ῐκνεισθω", "~ῐκνεισθων", "~ῐκνεισθων";
    imperfect_mid_1: "~ῑκνουμην", _, "~ῑκνουμεθᾰ";
    imperfect_mid_2: "~ῑκνου", "~ῑκνεισθον", _;
    imperfect_mid_3: "~ῑκνειτο", _, "~ῑκνουντο";
    imperfect_pass_2: _, _, "~ῑκνεισθε";
    imperfect_pass_3: _, "~ῑκνεισθην", _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "~ῑχθον", _;
    perfect_ind_mid_3: "~ῑκται", _, "~ῑγᾰται";
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: "~ῑξο", _, "~ῑχθε";
    perfect_imperative_mid_3: _, _, "~ῑχθων";
    infinitive_pres: _, _, "~ῐκνεισθαι";
    participle_pres: _, _, "~ῐκνουμενος";
    ),
    // Καταπετροω: 1 word (καταπετροω). Like Λαλαγεω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("καταπετροω", 1, "~α~α~οω", like Λαλαγεω;
    stem lemma: "~ᾰ~ᾰ~- like γῡροω";
    stem imperfect: "~ᾰ~ε~ου- like καταπετροω";
    stem future_ind_act_1_sg: "~ᾰ~ᾰ~ωσ- like ποιεω";
    stem pass_: "~ᾰ~ᾰ~ωθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ᾰ~ε~ωσ- like εὐλογεω";
    stem aorist_ind_pass_1_sg: "~ᾰ~ε~ωθητον- like ἐλπω";
    stem aorist_subj_act_1_sg: "~ᾰ~ᾰ~ωσ- like ποιεω";
    stem pass: "~ᾰ~ᾰ~ωθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ᾰ~ε~ωκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ᾰ~ε~ωμ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ᾰ~ε~ω- like εὐλογεω";
    stem pluperfect_act: "~ᾰ~ε~ωκ- like ἀφορῐζω";
    stem pluperfect: "~ᾰ~ε~ω- like εὐλογεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    stem aorist_ind_pass_1_sg: "~ᾰ~ᾰ~θητον- like ποιεω";
    stem pass: "~ᾰ~ᾰ~θ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~ε~ᾰλᾰ~μ- like λαλαχευομαι";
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
    // Μικρογρᾰφεω: 1 word (μικρογρᾰφεω). Like Διπλᾰσῐοομαι, except in 21 cells: ind_act_3 du, ind_mid_2 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_1 sg, ….
    conjugation!("μικρογρᾰφεω", 1, "~ι~εω", like Διπλᾰσῐοομαι;
    stem lemma: "~ῐ~- like ποιεω";
    ind_act_3: _, derived, _;
    ind_mid_2: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_1: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Λῐνοστᾰτεω: 1 word (λῐνοστᾰτεω). Like Ἐκκᾰλεω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λῐνοστᾰτεω", 1, "~ῐ~ᾰ~εω", like Ἐκκᾰλεω;
    stem lemma: "~ι~α~- like ποιεω";
    stem imperfect: "~ι~α~- like ποιεω";
    stem future_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass_: "~ι~α~ηθησ- like ποιεω";
    stem aorist_ind_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ι~α~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~ι~α~ησ- like ποιεω";
    stem pass: "~ι~α~ηθ- like ποιεω";
    stem perfect_ind_act_1_sg: "~ελι~α~ηκ- like ἀναιρεω";
    stem perfect_ind_mid_1_sg: "~ελι~α~ημ- like ἀναιρεω";
    stem perfect_ind_mid_2_sg: "~ελι~α~η- like λᾰγοθηρεω";
    stem pluperfect_act: "~ελι~α~ηκ- like σκοπεω";
    stem pluperfect: "~ελι~α~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ἀδησᾰ: 1 word (ἀδησᾰ). Like Ἐφᾰγον, except in 1 cell: ind_act_1 sg.
    conjugation!("ἀδησᾰ", 1, "~σᾰ", like Ἐφᾰγον;
    stem aorist_ind_act_1_sg: "~σ- like ξυνναυμᾰχεω";
    stem aorist_subj_act_1_sg: "~σ- like ξυνναυμᾰχεω";
    stem perfect_ind_act_1_sg: "~κ- like ἀναιρεω";
    ind_act_1: "~σᾰ", _, _;
    ),
    // Ἰχᾰνᾰω: 1 word (ἰχᾰνᾰω). Like Μικρογρᾰφεω, except in 19 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("ἰχᾰνᾰω", 1, "~ᾰ~ᾰω", like Μικρογρᾰφεω;
    stem lemma: "~α~- like φοιτᾰω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Μᾰστῐγοω: 1 word (μᾰστῐγοω). Like Μηχᾰνορρᾰφεω, except in 21 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("μᾰστῐγοω", 1, "~ᾰ~ῐ~οω", like Μηχᾰνορρᾰφεω;
    stem lemma: "~α~ι~- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_act_2: _, _, derived;
    opt_act_3: _, _, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    ),
    // Βᾰρβᾰροομαι: 1 word (βᾰρβᾰροομαι). Like Ἀποστατεω, except in 39 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("βᾰρβᾰροομαι", 1, "~ᾰ~ᾰροομ~ι", like Ἀποστατεω;
    stem aorist_ind_pass_1_sg: "~α~~ρωθητον- like ποιεω";
    stem pass: "~α~~ρωθ- like ποιεω";
    stem perfect_ind_mid_1_sg: "~εβα~~ρωμ- like ἐξικνεομαι";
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
    perfect_ind_mid_2: _, "~εβα~~ρωσθον", _;
    perfect_ind_mid_3: "~εβα~~ρωται", _, "~εβα~~ρωνται";
    perfect_subj_mid_3: _, derived, _;
    perfect_imperative_mid_2: "~εβα~~ρωσο", _, "~εβα~~ρωσθε";
    perfect_imperative_mid_3: _, _, "~εβα~~ρωσθων";
    infinitive_pres: derived, _, _;
    participle_pres: derived, _, _;
    ),
    // Ᾰχρονῐζομαι: 1 word (ᾰχρονῐζομαι). Like Μηκᾰομαι, except in 99 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ᾰχρονῐζομαι", 1, "ᾰ~ζομαι", like Μηκᾰομαι;
    stem imperfect: "~ζ- like ᾰχρονῐζομαι";
    stem aorist_ind_act_1_sg: "~σ- like ᾰχρονῐζομαι";
    stem aorist_ind_pass_1_sg: "~σθητον- like ᾰχρονῐζομαι";
    stem pass: "~σθ- like ᾰχρονῐζομαι";
    ind_act_1: "ᾰ~ζομαι", _, _;
    ind_mid_1: "α~ζομαι", _, "α~ζομεθᾰ";
    ind_mid_2: "α~ζῃ|α~ζει", "α~ζεσθον", _;
    ind_pass_2: _, _, "α~ζεσθε";
    ind_pass_3: "α~ζεται", _, "α~ζονται";
    subj_mid_1: "α~ζωμαι", _, _;
    subj_mid_2: "α~ζῃ", "α~ζησθον", _;
    subj_mid_3: _, _, "α~ζωνται";
    subj_pass_1: _, _, "α~ζωμεθᾰ";
    subj_pass_2: "α~ζῃ", _, "α~ζησθε";
    subj_pass_3: "α~ζηται", _, _;
    opt_mid_1: "α~ζοιμην", _, "α~ζοιμεθᾰ";
    opt_mid_2: "α~ζοιο", "α~ζοισθον", _;
    opt_mid_3: "α~ζοιτο", "α~ζοισθην", "α~ζοιντο";
    opt_pass_2: _, _, "α~ζοισθε";
    present_imperative_mid_2: "α~ζου", _, "α~ζεσθε";
    present_imperative_mid_3: _, _, "α~ζεσθων";
    present_imperative_pass_2: _, _, "α~ζεσθε";
    present_imperative_pass_3: "α~ζεσθω", "α~ζεσθων", "α~ζεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_1: "α~ουμαι", _, _;
    future_ind_mid_2: "α~ει|α~ῃ", "α~εισθον", _;
    future_ind_pass_1: "α~σθησομαι", _, _;
    future_ind_pass_2: "α~σθησῃ|α~σθησει", _, _;
    future_ind_pass_3: _, "α~σθησεσθον", _;
    future_opt_mid_1: "α~οιμην", _, "α~οιμεθᾰ";
    future_opt_mid_2: "α~οιο", "α~οισθον", "α~οισθε";
    future_opt_mid_3: "α~οιτο", _, "α~οιντο";
    aorist_subj_mid_1: _, _, "α~σωμεθᾰ";
    aorist_subj_mid_2: "α~σῃ", "α~σησθον", _;
    aorist_opt_mid_1: "α~σαιμην", _, _;
    aorist_imperative_mid_2: "α~σαι", "α~σᾰσθον", _;
    aorist_imperative_mid_3: _, _, "α~σᾰσθων";
    perfect_ind_mid_1: _, _, "α%ε~σμεθᾰ";
    perfect_ind_mid_2: _, "α%ε~σθον", _;
    perfect_ind_mid_3: "α%ε~σται", _, "α%ε~δᾰται";
    perfect_ind_pass_1: "α%ε~σμαι", _, _;
    perfect_ind_pass_2: "α%ε~σαι", _, "α%ε~σθε";
    perfect_subj_mid_1: _, _, "α%ε~σμένοι ὦμεν";
    perfect_subj_mid_2: "α%ε~σμένος ᾖς", "α%ε~σμένω ἦτον", "α%ε~σμένοι ἦτε";
    perfect_subj_mid_3: "α%ε~σμένος ᾖ", _, "α%ε~σμένοι ὦσῐ|α%ε~σμένοι ὦσῐν";
    perfect_subj_pass_1: "α%ε~σμένος ὦ", _, _;
    perfect_opt_mid_1: "α%ε~σμένος εἴην", _, "α%ε~σμένοι εἴημεν";
    perfect_opt_mid_2: "α%ε~σμένος εἴης", "α%ε~σμένω εἴητον", "α%ε~σμένοι εἴητε";
    perfect_opt_mid_3: "α%ε~σμένος εἴη", "α%ε~σμένω εἰήτην", "α%ε~σμένοι εἴησᾰν";
    perfect_imperative_mid_2: "α%ε~σο", _, "α%ε~σθε";
    perfect_imperative_mid_3: _, _, "α%ε~σθων";
    perfect_imperative_pass_2: _, _, "α%ε~σθε";
    perfect_imperative_pass_3: "α%ε~σθω", "α%ε~σθων", "α%ε~σθων";
    pluperfect_mid_1: "ε%ε~σμην", _, _;
    pluperfect_mid_2: "ε%ε~σο", "ε%ε~σθον", _;
    pluperfect_mid_3: "ε%ε~στο", _, "ε%ε~δᾰτο";
    pluperfect_pass_1: _, _, "ε%ε~σμεθᾰ";
    pluperfect_pass_2: _, _, "ε%ε~σθε";
    pluperfect_pass_3: _, "ε%ε~σθην", _;
    infinitive_pres: _, _, "α~ζεσθαι";
    infinitive_perf: _, "α%ε~σθαι", _;
    participle_pres: _, _, "α~ζομενος";
    participle_aor: _, "α~σᾰμενος", _;
    participle_perf: _, _, "α%ε~σμενος";
    ),
    // Εκῑᾰθον: 1 word (εκῑᾰθον). Like Ἐφᾰγον, except in 22 cells: ind_act_1 sg, aorist_ind_act_1 sg, aorist_ind_act_1 pl, aorist_ind_act_2 sg, aorist_ind_act_2 du, aorist_ind_act_3 sg, ….
    conjugation!("εκῑᾰθον", 1, "ε~ον", like Ἐφᾰγον;
    ind_act_1: "ε~ον", _, _;
    aorist_ind_act_1: "ε~ον", _, "ε~ομεν";
    aorist_ind_act_2: "ε~ες", "ε~ετον", _;
    aorist_ind_act_3: "ε~ε|ε~εν", _, "ε~ον";
    aorist_subj_act_1: "α~ω", _, _;
    aorist_subj_act_2: _, _, "α~ητε";
    aorist_subj_act_3: "α~ῃ", "α~ητον", "α~ωσῐ|α~ωσῐν";
    aorist_opt_act_1: "α~οιμῐ", _, "α~οιμεν";
    aorist_opt_act_2: "α~οις", _, _;
    aorist_opt_act_3: "α~οι", _, "α~οιεν";
    aorist_imperative_act_2: "α~ε", _, "α~ετε";
    aorist_imperative_act_3: _, _, "α~οντων";
    infinitive_aor: "α~ειν", _, _;
    participle_aor: "α~ων", _, _;
    ),
    // Ῐστᾰμαι: 1 word (ῐστᾰμαι). Like Πεπνῡμαι, except in 30 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, subj_mid_1 sg, ….
    conjugation!("ῐστᾰμαι", 1, "ῐ~ᾰμαι", like Πεπνῡμαι;
    stem pass: "~ηθ- like ῐστᾰμαι";
    ind_act_1: "ῐ~ᾰμαι", _, _;
    ind_mid_1: "ι~ᾰμαι", _, "ι~ᾰμεθᾰ";
    ind_mid_2: "ι~ᾰσαι|ι~ᾳ|ι~ῃ", "ι~ᾰσθον", _;
    subj_mid_1: "ι~ωμαι|ι~ωμαι", _, _;
    subj_mid_2: "ι~ῃ", "ι~ησθον", _;
    subj_mid_3: _, _, "ι~ωνται";
    opt_mid_1: "ι~αιμην", _, "ι~αιμεθᾰ";
    opt_mid_2: "ι~αιο", "ι~αισθον", _;
    opt_mid_3: "ι~αιτο", "ι~αισθην", "ι~αιντο";
    present_imperative_mid_2: "ι~ᾰσο|ι~ω", _, "ι~ᾰσθε";
    present_imperative_mid_3: _, _, "ι~ᾰσθων";
    future_ind_mid_1: "ι~ησομαι", _, _;
    future_ind_mid_2: "ι~ησῃ|ι~ησει", "ι~ησεσθον", _;
    future_opt_mid_1: "ι~ησοιμην", _, "ι~ησοιμεθᾰ";
    future_opt_mid_2: "ι~ησοιο", "ι~ησοισθον", "ι~ησοισθε";
    future_opt_mid_3: "ι~ησοιτο", _, "ι~ησοιντο";
    aorist_ind_pass_2: _, derived, _;
    ),
    // Ᾰκλαω: 1 word (ᾰκλαω). Like Ἐφᾰγον, except in 91 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ᾰκλαω", 1, "ᾰ~αω", like Ἐφᾰγον;
    stem aorist_ind_act_1_sg: "~ᾰσ- like ᾰκλαω";
    stem aorist_subj_act_1_sg: "~ᾰσ- like ᾰκλαω";
    stem pass: "~ασθ- like ᾰχρονῐζομαι";
    stem perfect_ind_mid_1_sg: "~ᾰσμ- like ᾰκλαω";
    ind_act_1: "α~ω", _, "α~ωμεν";
    ind_act_2: "α~ᾳς", "α~ᾱτον", _;
    ind_act_3: "α~ᾳ", _, "α~ωσῐ|α~ωσῐν";
    ind_mid_1: "α~ωμαι", _, "α~ωμεθᾰ";
    ind_mid_2: "α~ᾳ", _, _;
    ind_mid_3: _, "α~ᾱσθον", _;
    ind_pass_2: _, "α~ᾱσθον", "α~ᾱσθε";
    ind_pass_3: "α~ᾱται", "α~ᾱσθον", "α~ωνται";
    subj_act_1: "α~ω", _, "α~ωμεν";
    subj_act_2: "α~ᾳς", _, _;
    subj_act_3: "α~ᾳ", "α~ᾱτον", "α~ωσῐ|α~ωσῐν";
    subj_mid_2: _, "α~ᾱσθον", _;
    subj_mid_3: _, _, "α~ωνται";
    subj_pass_1: "α~ωμαι", _, "α~ωμεθᾰ";
    subj_pass_2: _, _, "α~ᾱσθε";
    subj_pass_3: "α~ᾱται", _, _;
    opt_act_1: "α~ῳην|α~ῳμῐ", _, "α~ῳμεν|α~ῳημεν";
    opt_act_2: "α~ῳης|α~ῳς", "α~ῳτον|α~ῳητον", "α~ῳτε|α~ῳητε";
    opt_act_3: "α~ῳη|α~ῳ", "α~ῳτην|α~ῳητην", "α~ῳεν|α~ῳησᾰν";
    opt_mid_1: "α~ῳμην", _, "α~ῳμεθᾰ";
    opt_mid_2: "α~ῳο", "α~ῳσθον", _;
    opt_mid_3: "α~ῳτο", "α~ῳσθην", "α~ῳντο";
    opt_pass_2: _, _, "α~ῳσθε";
    present_imperative_act_2: "α~ᾱ", _, "α~ᾱτε";
    present_imperative_act_3: _, _, "α~ωντων";
    present_imperative_mid_2: "α~ω", "α~ᾱσθον", "α~ᾱσθε";
    present_imperative_mid_3: _, _, "α~ᾱσθων";
    present_imperative_pass_2: _, "α~ᾱσθον", "α~ᾱσθε";
    present_imperative_pass_3: "α~ᾱσθω", "α~ᾱσθων", "α~ᾱσθων";
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "ἀ%ε~ᾰσθον", _;
    perfect_ind_mid_3: "ἀ%ε~ᾰσται", _, "ἀ%ε~ᾰσᾰται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἀ%ε~ᾰσαι", _, "ἀ%ε~ᾰσθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἀ%ε~ᾰσο", _, "ἀ%ε~ᾰσθε";
    perfect_imperative_mid_3: _, _, "ἀ%ε~ᾰσθων";
    perfect_imperative_pass_2: _, _, "ἀ%ε~ᾰσθε";
    perfect_imperative_pass_3: "ἀ%ε~ᾰσθω", "ἀ%ε~ᾰσθων", "ἀ%ε~ᾰσθων";
    infinitive_pres: "α~ᾱν", _, "α~ᾱσθαι";
    infinitive_perf: _, "ἀ%ε~ᾰσθαι", _;
    participle_pres: "α~ων", _, "α~ωμενος";
    ),
    // Ιστεω: 1 word (ιστεω). Like Ερεω, except in 63 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ιστεω", 1, "ι~εω", like Ερεω;
    stem future_ind_act_1_sg: "~ησ- like ιστεω";
    stem pass_: "~ηθησ- like ιστεω";
    stem aorist_subj_act_1_sg: "~ησ- like ιστεω";
    ind_act_1: "ῐ~ω", _, "ῐ~ουμεν";
    ind_act_2: "ῐ~εις", "ῐ~ειτον", _;
    ind_act_3: "ῐ~ει", _, "ῐ~ουσῐ|ῐ~ουσῐν";
    ind_mid_1: "ῐ~ουμαι", _, "ῐ~ουμεθᾰ";
    ind_mid_2: "ῐ~ει|ῐ~ῃ", _, _;
    ind_mid_3: _, "ῐ~εισθον", _;
    ind_pass_2: _, "ῐ~εισθον", "ῐ~εισθε";
    ind_pass_3: "ῐ~ειται", "ῐ~εισθον", "ῐ~ουνται";
    subj_act_1: "ῐ~ω", _, "ῐ~ωμεν";
    subj_act_2: "ῐ~ῃς", _, _;
    subj_act_3: "ῐ~ῃ", "ῐ~ητον", "ῐ~ωσῐ|ῐ~ωσῐν";
    subj_mid_2: _, "ῐ~ησθον", _;
    subj_mid_3: _, _, "ῐ~ωνται";
    subj_pass_1: "ῐ~ωμαι", _, "ῐ~ωμεθᾰ";
    subj_pass_2: _, _, "ῐ~ησθε";
    subj_pass_3: "ῐ~ηται", _, _;
    opt_act_1: "ῐ~οιην|ῐ~οιμῐ", _, "ῐ~οιμεν|ῐ~οιημεν";
    opt_act_2: "ῐ~οιης|ῐ~οις", "ῐ~οιτον|ῐ~οιητον", "ῐ~οιτε|ῐ~οιητε";
    opt_act_3: "ῐ~οιη|ῐ~οι", "ῐ~οιτην|ῐ~οιητην", "ῐ~οιεν|ῐ~οιησᾰν";
    opt_mid_1: "ῐ~οιμην", _, "ῐ~οιμεθᾰ";
    opt_mid_2: "ῐ~οιο", "ῐ~οισθον", _;
    opt_mid_3: "ῐ~οιτο", "ῐ~οισθην", "ῐ~οιντο";
    opt_pass_2: _, _, "ῐ~οισθε";
    present_imperative_act_2: "ῐ~ει", _, "ῐ~ειτε";
    present_imperative_act_3: _, _, "ῐ~ουντων";
    present_imperative_mid_2: "ῐ~ου", "ῐ~εισθον", "ῐ~εισθε";
    present_imperative_mid_3: _, _, "ῐ~εισθων";
    present_imperative_pass_2: _, "ῐ~εισθον", "ῐ~εισθε";
    present_imperative_pass_3: "ῐ~εισθω", "ῐ~εισθων", "ῐ~εισθων";
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    infinitive_pres: "ῐ~ειν", _, "ῐ~εισθαι";
    participle_pres: "ῐ~ων", _, "ῐ~ουμενος";
    ),
    // Εισκᾰτοικεω: 1 word (εισκᾰτοικεω). Like Πεμπω, except in 59 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("εισκᾰτοικεω", 1, "ε~οι~εω", like Πεμπω;
    stem lemma: "~οι~- like ερεω";
    stem imperfect: "~ῳ~- like ποιεω";
    stem future_ind_act_1_sg: "~οι~ησ- like εισκᾰτοικεω";
    stem pass_: "~οι~ηθησ- like εισκᾰτοικεω";
    stem aorist_ind_act_1_sg: "~ῳ~ησ- like ποιεω";
    stem aorist_ind_pass_1_sg: "~ῳ~ηθητον- like ποιεω";
    stem aorist_subj_act_1_sg: "~οι~ησ- like εισκᾰτοικεω";
    stem pass: "~οι~ηθ- like μᾰρτῠρεω";
    stem perfect_ind_act_1_sg: "~ῳ~ηκ- like σκοπεω";
    stem perfect_ind_mid_1_sg: "~ῳ~ημ- like σκοπεω";
    stem perfect_ind_mid_2_sg: "~ῳ~η- like σκοπεω";
    stem pluperfect_act: "~ῳ~ηκ- like σκοπεω";
    stem pluperfect: "~ῳ~η- like σκοπεω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
    opt_pass_3: derived, derived, derived;
    present_imperative_act_2: _, derived, _;
    present_imperative_pass_2: derived, _, _;
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: _, derived, _;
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
    // Ᾰβοαω: 1 word (ᾰβοαω). Like Ᾰκᾰλεω, except in 102 cells: ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ind_mid_1 sg, ….
    conjugation!("ᾰβοαω", 1, "ᾰ~αω", like Ᾰκᾰλεω;
    stem imperfect: "~- like ᾰβοαω";
    stem future_ind_act_1_sg: "~ησ- like ᾰβοαω";
    stem pass_: "~ηθησ- like ᾰποκρῑνομαι";
    stem aorist_ind_act_1_sg: "~ησ- like ᾰκλαω";
    stem aorist_ind_pass_1_sg: "~ηθητον- like ᾰχρονῐζομαι";
    stem aorist_subj_act_1_sg: "~ησ- like ᾰβοαω";
    stem pass: "~ηθ- like ᾰποκρῑνομαι";
    stem perfect_ind_act_1_sg: "~ηκ- like ᾰβοαω";
    stem perfect_ind_mid_1_sg: "~ημ- like ᾰκλαω";
    ind_act_1: _, _, "ἀ~ωμεν";
    ind_act_2: "ἀ~ᾳς", "ἀ~ᾱτον", _;
    ind_act_3: "ἀ~ᾳ", _, "ἀ~ωσῐ|ἀ~ωσῐν";
    ind_mid_1: "ἀ~ωμαι", _, "ἀ~ωμεθᾰ";
    ind_mid_2: "ἀ~ᾳ", _, _;
    ind_mid_3: _, "ἀ~ᾱσθον", _;
    ind_pass_2: _, "ἀ~ᾱσθον", "ἀ~ᾱσθε";
    ind_pass_3: "ἀ~ᾱται", "ἀ~ᾱσθον", "ἀ~ωνται";
    subj_act_2: "ἀ~ᾳς", _, _;
    subj_act_3: "ἀ~ᾳ", "ἀ~ᾱτον", "ἀ~ωσῐ|ἀ~ωσῐν";
    subj_mid_2: _, "ἀ~ᾱσθον", _;
    subj_pass_2: _, _, "ἀ~ᾱσθε";
    subj_pass_3: "ἀ~ᾱται", _, _;
    opt_act_1: "ἀ~ῳην|ἀ~ῳμῐ", _, "ἀ~ῳμεν|ἀ~ῳημεν";
    opt_act_2: "ἀ~ῳης|ἀ~ῳς", "ἀ~ῳτον|ἀ~ῳητον", "ἀ~ῳτε|ἀ~ῳητε";
    opt_act_3: "ἀ~ῳη|ἀ~ῳ", "ἀ~ῳτην|ἀ~ῳητην", "ἀ~ῳεν|ἀ~ῳησᾰν";
    opt_mid_1: "ἀ~ῳμην", _, "ἀ~ῳμεθᾰ";
    opt_mid_2: "ἀ~ῳο", "ἀ~ῳσθον", _;
    opt_mid_3: "ἀ~ῳτο", "ἀ~ῳσθην", "ἀ~ῳντο";
    opt_pass_2: _, _, "ἀ~ῳσθε";
    present_imperative_act_2: "ἀ~ᾱ", _, "ἀ~ᾱτε";
    present_imperative_act_3: _, _, "ἀ~ωντων";
    present_imperative_mid_2: "ἀ~ω", "ἀ~ᾱσθον", "ἀ~ᾱσθε";
    present_imperative_mid_3: _, _, "ἀ~ᾱσθων";
    present_imperative_pass_2: _, "ἀ~ᾱσθον", "ἀ~ᾱσθε";
    present_imperative_pass_3: "ἀ~ᾱσθω", "ἀ~ᾱσθων", "ἀ~ᾱσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, _, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_act_3: _, derived, _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_2: _, "ἀ%ε~ησθον", _;
    perfect_ind_mid_3: "ἀ%ε~ηται", _, "ἀ%ε~ηνται";
    perfect_ind_pass_1: _, _, derived;
    perfect_ind_pass_2: "ἀ%ε~ησαι", _, "ἀ%ε~ησθε";
    perfect_subj_mid_3: _, derived, _;
    perfect_subj_pass_1: _, _, derived;
    perfect_subj_pass_2: derived, derived, derived;
    perfect_subj_pass_3: derived, derived, derived;
    perfect_opt_pass_1: derived, _, derived;
    perfect_opt_pass_2: derived, derived, derived;
    perfect_opt_pass_3: derived, derived, derived;
    perfect_imperative_mid_2: "ἀ%ε~ησο", _, "ἀ%ε~ησθε";
    perfect_imperative_mid_3: _, _, "ἀ%ε~ησθων";
    perfect_imperative_pass_2: _, _, "ἀ%ε~ησθε";
    perfect_imperative_pass_3: "ἀ%ε~ησθω", "ἀ%ε~ησθων", "ἀ%ε~ησθων";
    pluperfect_act_1: "ε%ε~ηκειν|ε%ε~ηκη", _, _;
    pluperfect_act_2: "ε%ε~ηκεις|ε%ε~ηκης", _, _;
    pluperfect_act_3: "ε%ε~ηκει|ε%ε~ηκειν", _, _;
    pluperfect_mid_1: "ε%ε~ημην", _, _;
    pluperfect_mid_2: "ε%ε~ησο", "ε%ε~ησθον", _;
    pluperfect_mid_3: "ε%ε~ητο", _, "ε%ε~ηντο";
    pluperfect_pass_1: _, _, "ε%ε~ημεθᾰ";
    pluperfect_pass_2: _, _, "ε%ε~ησθε";
    pluperfect_pass_3: _, "ε%ε~ησθην", _;
    infinitive_pres: "ἀ~ᾱν", _, "ἀ~ᾱσθαι";
    infinitive_perf: _, "ἀ%ε~ησθαι", _;
    participle_pres: _, _, "ἀ~ωμενος";
    ),
    // Ισκεπτομαι: 1 word (ισκεπτομαι). Like Μηκᾰομαι, except in 93 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ισκεπτομαι", 1, "ι~πτομαι", like Μηκᾰομαι;
    stem imperfect: "~πτ- like ᾰχρονῐζομαι";
    stem future_ind_act_1_sg: "~ψ- like ισκεπτομαι";
    stem pass_: "~πησ- like ιστεω";
    stem aorist_ind_act_1_sg: "~ψ- like ᾰχρονῐζομαι";
    stem aorist_ind_pass_1_sg: "~- like ισκεπτομαι";
    stem aorist_subj_act_1_sg: "~ψ- like ισκεπτομαι";
    ind_act_1: "ι~πτομαι", _, _;
    ind_mid_1: "ῐ~πτομαι", _, "ῐ~πτομεθᾰ";
    ind_mid_2: "ῐ~πτῃ|ῐ~πτει", "ῐ~πτεσθον", _;
    ind_pass_2: _, _, "ῐ~πτεσθε";
    ind_pass_3: "ῐ~πτεται", _, "ῐ~πτονται";
    subj_mid_1: "ῐ~πτωμαι", _, _;
    subj_mid_2: "ῐ~πτῃ", "ῐ~πτησθον", _;
    subj_mid_3: _, _, "ῐ~πτωνται";
    subj_pass_1: _, _, "ῐ~πτωμεθᾰ";
    subj_pass_2: "ῐ~πτῃ", _, "ῐ~πτησθε";
    subj_pass_3: "ῐ~πτηται", _, _;
    opt_mid_1: "ῐ~πτοιμην", _, "ῐ~πτοιμεθᾰ";
    opt_mid_2: "ῐ~πτοιο", "ῐ~πτοισθον", _;
    opt_mid_3: "ῐ~πτοιτο", "ῐ~πτοισθην", "ῐ~πτοιντο";
    opt_pass_2: _, _, "ῐ~πτοισθε";
    present_imperative_mid_2: "ῐ~πτου", _, "ῐ~πτεσθε";
    present_imperative_mid_3: _, _, "ῐ~πτεσθων";
    present_imperative_pass_2: _, _, "ῐ~πτεσθε";
    present_imperative_pass_3: "ῐ~πτεσθω", "ῐ~πτεσθων", "ῐ~πτεσθων";
    imperfect_pass_1: derived, _, derived;
    imperfect_pass_2: derived, derived, _;
    imperfect_pass_3: derived, _, derived;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    aorist_subj_pass_1: "ῐ~φθω|ῐ~πω", _, "ῐ~φθωμεν|ῐ~πωμεν";
    aorist_subj_pass_2: "ῐ~φθῃς|ῐ~πῃς", "ῐ~φθητον|ῐ~πητον", "ῐ~φθητε|ῐ~πητε";
    aorist_subj_pass_3: "ῐ~φθῃ|ῐ~πῃ", _, "ῐ~φθωσῐ|ῐ~φθωσῐν|ῐ~πωσῐ|ῐ~πωσῐν";
    aorist_opt_pass_1: "ῐ~φθειην|ῐ~πειην", _, "ῐ~φθειμεν|ῐ~φθειημεν|ῐ~πειμεν|ῐ~πειημεν";
    aorist_opt_pass_2: "ῐ~φθειης|ῐ~πειης", "ῐ~φθειτον|ῐ~φθειητον|ῐ~πειτον|ῐ~πειητον", "ῐ~φθειτε|ῐ~φθειητε|ῐ~πειτε|ῐ~πειητε";
    aorist_opt_pass_3: "ῐ~φθειη|ῐ~πειη", "ῐ~φθειτην|ῐ~φθειητην|ῐ~πειτην|ῐ~πειητην", "ῐ~φθειεν|ῐ~φθειησᾰν|ῐ~πειεν|ῐ~πειησᾰν";
    aorist_imperative_pass_2: "ῐ~φθητῐ|ῐ~πηθῐ", _, _;
    aorist_imperative_pass_3: "ῐ~φθητω|ῐ~πητω", "ῐ~φθητων|ῐ~πητων", "ῐ~φθεντων|ῐ~πεντων";
    perfect_ind_mid_1: _, _, "ε~μμεθᾰ";
    perfect_ind_mid_2: _, "ε~φθον", _;
    perfect_ind_mid_3: "ε~πται", _, "ε~πᾰται";
    perfect_ind_pass_1: "ε~μμαι", _, _;
    perfect_ind_pass_2: "ε~ψαι", _, "ε~φθε";
    perfect_subj_mid_1: _, _, "ε~μμένοι ὦμεν";
    perfect_subj_mid_2: "ε~μμένος ᾖς", "ε~μμένω ἦτον", "ε~μμένοι ἦτε";
    perfect_subj_mid_3: "ε~μμένος ᾖ", _, "ε~μμένοι ὦσῐ|ε~μμένοι ὦσῐν";
    perfect_subj_pass_1: "ε~μμένος ὦ", _, _;
    perfect_opt_mid_1: "ε~μμένος εἴην", _, "ε~μμένοι εἴημεν";
    perfect_opt_mid_2: "ε~μμένος εἴης", "ε~μμένω εἴητον", "ε~μμένοι εἴητε";
    perfect_opt_mid_3: "ε~μμένος εἴη", "ε~μμένω εἰήτην", "ε~μμένοι εἴησᾰν";
    perfect_imperative_mid_2: "ε~ψο", _, "ε~φθε";
    perfect_imperative_mid_3: _, _, "ε~φθων";
    perfect_imperative_pass_2: _, _, "ε~φθε";
    perfect_imperative_pass_3: "ε~φθω", "ε~φθων", "ε~φθων";
    infinitive_pres: _, _, "ῐ~πτεσθαι";
    infinitive_aor: _, _, "ῐ~φθηναι|ῐ~πηναι";
    infinitive_perf: _, "ε~φθαι", _;
    participle_pres: _, _, "ῐ~πτομενος";
    participle_aor: _, _, "ῐ~φθεις|ῐ~πεις";
    participle_perf: _, _, "ε~μμενος";
    ),
    // Δειδῐᾰ: 1 word (δειδῐᾰ). Like Κεκᾰδον, except in 8 cells: ind_act_1 sg, future_ind_act_1 sg, future_ind_act_1 pl, future_ind_act_2 sg, future_ind_act_2 du, future_ind_act_3 pl, ….
    conjugation!("δειδῐᾰ", 1, "~~δῐᾰ", like Κεκᾰδον;
    stem aorist_ind_act_1_sg: "~~σ- like ποιεω";
    stem aorist_subj_act_1_sg: "~~σ- like ποιεω";
    stem perfect_ind_act_1_sg: "~δο~κ- like ἀναιρεω";
    ind_act_1: "~~δῐᾰ", _, _;
    future_ind_act_1: derived, _, derived;
    future_ind_act_2: derived, derived, _;
    future_ind_act_3: _, _, derived;
    aorist_subj_mid_2: derived, _, _;
    aorist_subj_mid_3: _, derived, _;
    ),
    // Λανθανομαι: 1 word (λανθανομαι). Like Μᾰστῐγοω, except in 19 cells: ind_act_3 du, ind_pass_1 sg, ind_pass_1 pl, ind_pass_2 sg, subj_mid_2 sg, subj_mid_3 du, ….
    conjugation!("λανθανομαι", 1, "~α~α~ομαι", like Μᾰστῐγοω;
    stem lemma: "~ᾰ~ᾰ~- like χρημᾰτῐζω";
    ind_act_3: _, derived, _;
    ind_pass_1: derived, _, derived;
    ind_pass_2: derived, _, _;
    subj_mid_2: derived, _, _;
    subj_mid_3: _, derived, _;
    subj_pass_2: derived, derived, _;
    subj_pass_3: _, derived, derived;
    opt_pass_1: derived, _, derived;
    opt_pass_2: derived, derived, _;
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
    // Ασκηνοω: 1 word (ασκηνοω). Like Εἰμῐ, except in 33 cells: ind_act_1 sg, ind_act_1 pl, ind_act_2 sg, ind_act_2 du, ind_act_3 sg, ind_act_3 pl, ….
    conjugation!("ασκηνοω", 1, "α~οω", like Εἰμῐ;
    stem future_ind_act_1_sg: "~ωσ- like ασκηνοω";
    stem aorist_ind_act_1_sg: "~ωσ- like ασκηνοω";
    stem aorist_subj_act_1_sg: "~ωσ- like ασκηνοω";
    stem perfect_ind_act_1_sg: "~ωκ- like ασκηνοω";
    ind_act_1: "ἀ~ω", _, "ἀ~ουμεν";
    ind_act_2: "ἀ~οις", "ἀ~ουτον", _;
    ind_act_3: "ἀ~οι", _, "ἀ~ουσῐ|ἀ~ουσῐν";
    subj_act_1: "ἀ~ω", _, "ἀ~ωμεν";
    subj_act_2: "ἀ~οις", "ἀ~ωτον", _;
    subj_act_3: "ἀ~οι", _, "ἀ~ωσῐ|ἀ~ωσῐν";
    opt_act_1: "ἀ~οιην|ἀ~οιμῐ", _, "ἀ~οιμεν|ἀ~οιημεν";
    opt_act_2: "ἀ~οιης|ἀ~οις", "ἀ~οιτον|ἀ~οιητον", "ἀ~οιτε|ἀ~οιητε";
    opt_act_3: "ἀ~οιη|ἀ~οι", "ἀ~οιτην|ἀ~οιητην", "ἀ~οιεν|ἀ~οιησᾰν";
    present_imperative_act_2: "ἀ~ου", _, "ἀ~ουτε";
    present_imperative_act_3: _, _, "ἀ~ουντων";
    imperfect_act_1: "ε~ουν", _, "ε~ουμεν";
    imperfect_act_2: "ε~ους", "ε~ουτον", "ε~ουτε";
    imperfect_act_3: "ε~ου", _, "ε~ουν";
    future_ind_act_3: _, derived, _;
    infinitive_pres: "ἀ~ουν", _, _;
    participle_pres: "ἀ~ων", _, _;
    ),
    // Ᾰποκρῑνομαι: 1 word (ᾰποκρῑνομαι). Like Κορινθιαζομαι, except in 81 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ᾰποκρῑνομαι", 1, "ᾰ~ο~ῑνομαι", like Κορινθιαζομαι;
    stem future_ind_act_1_sg: "~ο~ῐν- like ᾰποκρῑνομαι";
    stem pass_: "~ο~ῐθησ- like ᾰποκρῑνομαι";
    stem pass: "~ο~ῐθ- like ᾰποκρῑνομαι";
    stem perfect_ind_mid_2_sg: "~ο%ε~ῐ- like ᾰποκρῑνομαι";
    ind_act_1: "ᾰ~ο~ῑνομαι", _, _;
    ind_mid_1: "ἀ~ο~ῑνομαι", _, "ἀ~ο~ῑνομεθᾰ";
    ind_mid_2: "ἀ~ο~ῑνῃ|ἀ~ο~ῑνει", "ἀ~ο~ῑνεσθον", _;
    ind_pass_2: _, _, "ἀ~ο~ῑνεσθε";
    ind_pass_3: "ἀ~ο~ῑνεται", _, "ἀ~ο~ῑνονται";
    subj_mid_1: "ἀ~ο~ῑνωμαι", _, _;
    subj_mid_2: "ἀ~ο~ῑνῃ", "ἀ~ο~ῑνησθον", _;
    subj_mid_3: _, _, "ἀ~ο~ῑνωνται";
    subj_pass_1: _, _, "ἀ~ο~ῑνωμεθᾰ";
    subj_pass_2: "ἀ~ο~ῑνῃ", _, "ἀ~ο~ῑνησθε";
    subj_pass_3: "ἀ~ο~ῑνηται", _, _;
    opt_mid_1: "ἀ~ο~ῑνοιμην", _, "ἀ~ο~ῑνοιμεθᾰ";
    opt_mid_2: "ἀ~ο~ῑνοιο", "ἀ~ο~ῑνοισθον", _;
    opt_mid_3: "ἀ~ο~ῑνοιτο", "ἀ~ο~ῑνοισθην", "ἀ~ο~ῑνοιντο";
    opt_pass_2: _, _, "ἀ~ο~ῑνοισθε";
    present_imperative_mid_2: "ἀ~ο~ῑνου", _, "ἀ~ο~ῑνεσθε";
    present_imperative_mid_3: _, _, "ἀ~ο~ῑνεσθων";
    present_imperative_pass_2: _, _, "ἀ~ο~ῑνεσθε";
    present_imperative_pass_3: "ἀ~ο~ῑνεσθω", "ἀ~ο~ῑνεσθων", "ἀ~ο~ῑνεσθων";
    imperfect_mid_1: "ἀ~ε~ῑνομην", _, "ἀ~ε~ῑνομεθᾰ";
    imperfect_mid_2: "ἀ~ε~ῑνου", "ἀ~ε~ῑνεσθον", _;
    imperfect_mid_3: "ἀ~ε~ῑνετο", _, "ἀ~ε~ῑνοντο";
    imperfect_pass_2: _, _, "ἀ~ε~ῑνεσθε";
    imperfect_pass_3: _, "ἀ~ε~ῑνεσθην", _;
    future_ind_mid_3: _, derived, _;
    aorist_ind_mid_1: "ἀ~ε~ῑνᾰμην", _, _;
    aorist_ind_mid_2: "ἀ~ε~ῑνω", "ἀ~ε~ῑνᾰσθον", _;
    aorist_ind_pass_2: _, "ἀ~ε~ῐθητον", _;
    aorist_subj_mid_1: _, _, "ἀ~ο~ῑνωμεθᾰ";
    aorist_subj_mid_2: "ἀ~ο~ῑνῃ", "ἀ~ο~ῑνησθον", _;
    aorist_opt_mid_1: "ἀ~ο~ῑναιμην", _, _;
    aorist_imperative_mid_2: "ἀ~ο~ῑναι", "ἀ~ο~ῑνᾰσθον", _;
    aorist_imperative_mid_3: _, _, "ἀ~ο~ῑνᾰσθων";
    perfect_ind_mid_1: _, _, "ἀ~ο%ε~ῐμεθᾰ";
    perfect_ind_mid_3: _, derived, _;
    perfect_ind_pass_1: "ἀ~ο%ε~ῐμαι", _, _;
    perfect_ind_pass_2: _, derived, _;
    perfect_ind_pass_3: derived, derived, derived;
    perfect_subj_mid_1: _, _, "ἀ~ο%ε~ῐμένοι ὦμεν";
    perfect_subj_mid_2: "ἀ~ο%ε~ῐμένος ᾖς", "ἀ~ο%ε~ῐμένω ἦτον", "ἀ~ο%ε~ῐμένοι ἦτε";
    perfect_subj_mid_3: "ἀ~ο%ε~ῐμένος ᾖ", _, "ἀ~ο%ε~ῐμένοι ὦσῐ|ἀ~ο%ε~ῐμένοι ὦσῐν";
    perfect_subj_pass_1: "ἀ~ο%ε~ῐμένος ὦ", _, _;
    perfect_opt_mid_1: "ἀ~ο%ε~ῐμένος εἴην", _, "ἀ~ο%ε~ῐμένοι εἴημεν";
    perfect_opt_mid_2: "ἀ~ο%ε~ῐμένος εἴης", "ἀ~ο%ε~ῐμένω εἴητον", "ἀ~ο%ε~ῐμένοι εἴητε";
    perfect_opt_mid_3: "ἀ~ο%ε~ῐμένος εἴη", "ἀ~ο%ε~ῐμένω εἰήτην", "ἀ~ο%ε~ῐμένοι εἴησᾰν";
    perfect_imperative_mid_2: _, derived, _;
    perfect_imperative_pass_2: derived, derived, _;
    infinitive_pres: _, _, "ἀ~ο~ῑνεσθαι";
    infinitive_perf: _, _, derived;
    participle_pres: _, _, "ἀ~ο~ῑνομενος";
    participle_aor: _, "ἀ~ο~ῑνᾰμενος", _;
    participle_perf: _, _, "ἀ~ο%ε~ῐμενος";
    ),
    // Ιμιμνησκομαι: 1 word (ιμιμνησκομαι). Like Μηκᾰομαι, except in 74 cells: ind_act_1 sg, ind_mid_1 sg, ind_mid_1 pl, ind_mid_2 sg, ind_mid_2 du, ind_pass_2 pl, ….
    conjugation!("ιμιμνησκομαι", 1, "ιμι~σκομαι", like Μηκᾰομαι;
    stem future_ind_act_1_sg: "~σ- like ισκεπτομαι";
    stem pass_: "~σθησ- like ιστεω";
    stem aorist_ind_act_1_sg: "~σ- like ᾰχρονῐζομαι";
    stem aorist_ind_pass_1_sg: "~σθητον- like ᾰχρονῐζομαι";
    stem aorist_subj_act_1_sg: "~σ- like ισκεπτομαι";
    stem pass: "~σθ- like ιμιμνησκομαι";
    ind_act_1: "ιμι~σκομαι", _, _;
    ind_mid_1: "ῐ%ῐ~σκομαι", _, "ῐ%ῐ~σκομεθᾰ";
    ind_mid_2: "ῐ%ῐ~σκῃ|ῐ%ῐ~σκει", "ῐ%ῐ~σκεσθον", _;
    ind_pass_2: _, _, "ῐ%ῐ~σκεσθε";
    ind_pass_3: "ῐ%ῐ~σκεται", _, "ῐ%ῐ~σκονται";
    subj_mid_1: "ῐ%ῐ~σκωμαι", _, _;
    subj_mid_2: "ῐ%ῐ~σκῃ", "ῐ%ῐ~σκησθον", _;
    subj_mid_3: _, _, "ῐ%ῐ~σκωνται";
    subj_pass_1: _, _, "ῐ%ῐ~σκωμεθᾰ";
    subj_pass_2: "ῐ%ῐ~σκῃ", _, "ῐ%ῐ~σκησθε";
    subj_pass_3: "ῐ%ῐ~σκηται", _, _;
    opt_mid_1: "ῐ%ῐ~σκοιμην", _, "ῐ%ῐ~σκοιμεθᾰ";
    opt_mid_2: "ῐ%ῐ~σκοιο", "ῐ%ῐ~σκοισθον", _;
    opt_mid_3: "ῐ%ῐ~σκοιτο", "ῐ%ῐ~σκοισθην", "ῐ%ῐ~σκοιντο";
    opt_pass_2: _, _, "ῐ%ῐ~σκοισθε";
    present_imperative_mid_2: "ῐ%ῐ~σκου", _, "ῐ%ῐ~σκεσθε";
    present_imperative_mid_3: _, _, "ῐ%ῐ~σκεσθων";
    present_imperative_pass_2: _, _, "ῐ%ῐ~σκεσθε";
    present_imperative_pass_3: "ῐ%ῐ~σκεσθω", "ῐ%ῐ~σκεσθων", "ῐ%ῐ~σκεσθων";
    imperfect_mid_1: "ε%ῐ~σκομην", _, "ε%ῐ~σκομεθᾰ";
    imperfect_mid_2: "ε%ῐ~σκου", "ε%ῐ~σκεσθον", _;
    imperfect_mid_3: "ε%ῐ~σκετο", _, "ε%ῐ~σκοντο";
    imperfect_pass_2: _, _, "ε%ῐ~σκεσθε";
    imperfect_pass_3: _, "ε%ῐ~σκεσθην", _;
    future_ind_mid_3: _, derived, _;
    aorist_subj_mid_3: _, derived, _;
    perfect_ind_mid_1: _, _, "ῐ%ε~μεθᾰ";
    perfect_ind_mid_2: _, "ῐ%ε~σθον", _;
    perfect_ind_mid_3: "ῐ%ε~ται", _, "ῐ%ε~νται";
    perfect_ind_pass_1: "ῐ%ε~μαι", _, _;
    perfect_ind_pass_2: "ῐ%ε~σαι", _, "ῐ%ε~σθε";
    perfect_subj_mid_1: _, _, "ῐ%ε~μένοι ὦμεν";
    perfect_subj_mid_2: "ῐ%ε~μένος ᾖς", "ῐ%ε~μένω ἦτον", "ῐ%ε~μένοι ἦτε";
    perfect_subj_mid_3: "ῐ%ε~μένος ᾖ", _, "ῐ%ε~μένοι ὦσῐ|ῐ%ε~μένοι ὦσῐν";
    perfect_subj_pass_1: "ῐ%ε~μένος ὦ", _, _;
    perfect_opt_mid_1: "ῐ%ε~μένος εἴην", _, "ῐ%ε~μένοι εἴημεν";
    perfect_opt_mid_2: "ῐ%ε~μένος εἴης", "ῐ%ε~μένω εἴητον", "ῐ%ε~μένοι εἴητε";
    perfect_opt_mid_3: "ῐ%ε~μένος εἴη", "ῐ%ε~μένω εἰήτην", "ῐ%ε~μένοι εἴησᾰν";
    perfect_imperative_mid_2: "ῐ%ε~σο", _, "ῐ%ε~σθε";
    perfect_imperative_mid_3: _, _, "ῐ%ε~σθων";
    perfect_imperative_pass_2: _, _, "ῐ%ε~σθε";
    perfect_imperative_pass_3: "ῐ%ε~σθω", "ῐ%ε~σθων", "ῐ%ε~σθων";
    infinitive_pres: _, _, "ῐ%ῐ~σκεσθαι";
    infinitive_perf: _, "ῐ%ε~σθαι", _;
    participle_pres: _, _, "ῐ%ῐ~σκομενος";
    participle_perf: _, _, "ῐ%ε~μενος";
    ),
];
