//! Stained-glass familiars. All coordinates and colours come from local art,
//! never from the user's title, prompt or Markdown.
use crate::familiars;
use std::fmt::Write;

const PAL: [[&str; 4]; 6] = [
    ["#36eaff", "#2472ff", "#5421be", "#ffe49f"],
    ["#a9bcff", "#8854ff", "#4230ac", "#4defff"],
    ["#eaa9ff", "#a550ff", "#2e28bb", "#ffdb8d"],
    ["#c4faff", "#4484f8", "#3620a9", "#bc90ff"],
    ["#6aaaff", "#3255f1", "#6924c4", "#ffb8ee"],
    ["#b78cff", "#7050ff", "#4722a8", "#fffbad"],
];

const TEMPLATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 400 400" fill="none" stroke="#100c36" stroke-linecap="round" stroke-linejoin="round">
<defs>
<linearGradient id="azure" x1="0" x2=".42" y2="1">
 <stop stop-color="#f4ffff"/><stop offset=".19" stop-color="LIGHT"/><stop offset=".52" stop-color="MID"/><stop offset=".78" stop-color="SHADOW"/><stop offset="1" stop-color="#100b3a"/>
</linearGradient>
<linearGradient id="metal" x1=".1" x2=".94" y2=".56">
 <stop stop-color="#ffbd64"/><stop offset=".26" stop-color="#fff7cc"/><stop offset=".57" stop-color="#bd693c"/><stop offset=".77" stop-color="#ffdf8e"/><stop offset="1" stop-color="#ffb371"/>
</linearGradient>
<linearGradient id="bone" x2=".5" y2="1">
 <stop stop-color="#fffced"/><stop offset=".45" stop-color="#f8efcd"/><stop offset=".78" stop-color="#bbbeff"/><stop offset="1" stop-color="#7463d1"/>
</linearGradient>
<radialGradient id="iris" cx=".5" cy=".39" r=".57">
 <stop stop-color="#20184e"/><stop offset=".5" stop-color="SHADOW"/><stop offset=".82" stop-color="MID"/><stop offset="1" stop-color="LIGHT"/>
</radialGradient>
<path id="flash" d="M0 -22Q3 -3 17 0Q3 3 0 22Q-3 3 -17 0Q-3 -3 0 -22Z" stroke="none" fill="#fffddd"/>
<g id="stone" stroke-width="4"><path d="M0 -24 18 0 0 24 -18 0Z" fill="url(#metal)"/><path d="M0 -16 11 0 0 16 -11 0Z" fill="MID" stroke-width="2"/><path d="M-11 0 0-16 0 0 11 0 0 16Z" fill="LIGHT" stroke="none"/></g>
<g id="eye">
 <circle r="65" stroke-width="8" fill="url(#bone)"/>
 <path d="M-54 19Q-8 74 54 18Q44 55 3 61Q-39 61 -54 19" fill="#8877d8" stroke="none"/>
 <g transform="translate(GAZE -2)">
 <circle r="50" fill="url(#iris)" stroke-width="6"/>
 <circle r="42" stroke-width="10" stroke-dasharray="2 6" stroke="LIGHT" opacity=".9"/>
 <circle r="32" fill="#060929" stroke="ACCENT" stroke-width="3"/>
 <path d="M0-32Q20 0 0 32Q-20 0 0-32Z" fill="ACCENT" stroke="none"/>
 <path d="M0-22Q7 0 0 22Q-7 0 0-22Z" fill="#14113e" stroke="none"/>
 <circle cx="-21" cy="-22" r="10" stroke="none" fill="white"/><circle cx="-33" cy="-9" r="4" fill="white" stroke="none"/>
 <use xlink:href="#flash" transform="translate(27 21) scale(.62)"/>
 </g>
</g>
</defs>"##;

// Feathered wheels, the single observing pupil and its pierced brass rim.
const ANGEL: &str = r##"<defs>
<g id="feathers" stroke-width="7">
 <path d="M151 158 Q82 149 17 45 Q3 119 68 167 L28 146 Q22 190 78 214 L41 208 Q57 249 107 248 L76 262 Q94 283 146 267 L201 189Z" fill="url(#azure)" stroke="LIGHT" stroke-width="13"/>
 <path d="M151 158 Q82 149 17 45 Q3 119 68 167 L28 146 Q22 190 78 214 L41 208 Q57 249 107 248 L76 262 Q94 283 146 267 L201 189Z" fill="url(#azure)"/>
 <path d="M30 85Q44 148 147 177L88 144Q115 155 142 158Q72 133 30 85M43 170Q67 208 145 209L87 181 101 195Z" fill="url(#bone)" stroke-width="3"/>
 <path d="M68 167L125 191M73 212L114 222M100 247L130 239" stroke-width="5"/>
 <path d="M61 220L116 229 85 236M95 263L142 245 131 259" stroke="none" fill="LIGHT"/>
 <path d="M59 277Q122 289 155 227L186 273 Q143 347 38 338 Q72 330 88 308 L56 314 86 290Z" fill="url(#azure)"/>
 <path d="M82 325Q123 303 135 274L112 292 165 245 Q146 306 82 325" fill="LIGHT" stroke="none"/>
</g></defs>
<circle cx="200" cy="198" r="157" stroke="ACCENT" stroke-width="3"/>
<circle cx="200" cy="198" r="149" stroke="#d4faff" stroke-width="6" stroke-dasharray="1 13"/>
<use xlink:href="#feathers"/><use xlink:href="#feathers" transform="translate(400) scale(-1 1)"/>
<path d="M111 133L96 66 163 110 200 14 237 110 304 66 289 133 200 195Z" fill="url(#metal)" stroke-width="7"/>
<path d="M116 112L108 86 156 122M182 91L200 35 218 91 200 116Z M284 112L292 86 244 122" fill="SHADOW" stroke-width="4"/>
<use xlink:href="#stone" transform="translate(200 79)"/>
<path d="M200 384L162 311 200 265 238 311Z" fill="url(#metal)" stroke-width="7"/>
<path d="M200 367L200 310 226 311Z" fill="#8b493c" stroke="none"/>
<circle cx="200" cy="205" r="109" fill="url(#metal)" stroke-width="8"/>
<circle cx="200" cy="205" r="97" stroke-width="5" fill="#1b1746"/>
<circle cx="200" cy="205" r="88" stroke="ACCENT" stroke-dasharray="1 9" stroke-width="8"/>
<path d="M63 205Q200 43 337 205Q200 356 63 205Z" fill="url(#bone)" stroke-width="9"/>
<path d="M73 205Q154 126 245 160L285 174Q195 115 117 169Z" fill="#8077bf" stroke="none"/>
<use xlink:href="#eye" transform="translate(200 205) scale(1.08)"/>
<use xlink:href="#stone" transform="translate(200 311)"/>
<use xlink:href="#flash" transform="translate(102 148) scale(.8)"/><use xlink:href="#flash" x="277" y="268"/>"##;

// The clasp popped and the book grew a taste for fingers.
const MIMIC: &str = r##"<g transform="rotate(-9 200 200)">
<path d="M54 232L113 200 335 213 355 320 323 343 72 330Q35 313 54 232Z" stroke-width="10" fill="url(#azure)"/>
<path d="M63 259L331 247 342 309 87 305Q63 302 63 259" stroke-width="6" fill="url(#bone)"/>
<path d="M68 291L147 299 307 298 M106 280L331 276 M264 286L332 286 M67 273L114 280" stroke="#65529e" stroke-width="3"/>
<path d="M51 139L109 90 322 108 347 251Q201 285 54 245Z" fill="#100830" stroke-width="9"/>
<path d="M117 216Q162 177 217 221Q275 197 297 241Q271 260 221 259Z" stroke-width="5" fill="SHADOW"/>
<path d="M65 241L83 198 112 240 137 217 157 245 259 242 282 195 302 239 329 201 344 248 320 264 90 260Z" fill="url(#bone)" stroke-width="7"/>
<path d="M144 231Q208 203 261 231Q224 245 233 306Q242 385 152 368Q105 360 113 315Q171 352 159 298Q156 247 144 231Z" fill="#aa5dff" stroke-width="8"/>
<path d="M122 329Q183 401 231 312Q232 380 159 366Q123 361 122 329" fill="#6326d9" stroke="none"/>
<path d="M226 232Q178 245 199 317 M174 238L183 277" stroke-width="5" stroke="#432187"/>
<path d="M212 259Q201 272 215 301" stroke="#f3bfff" stroke-width="6"/>
<path d="M73 140Q72 186 110 206L128 156 145 186 172 155 193 191 215 142 251 173 269 124Q299 191 331 184L326 101 117 99Z" stroke-width="7" fill="url(#bone)"/>
<path d="M38 141L45 68Q46 41 83 42L317 59 349 97 346 137 74 155Q42 154 38 141Z" fill="url(#azure)" stroke-width="9"/>
<path d="M86 58L319 70 343 96 80 100Q56 81 86 58Z" fill="url(#bone)" stroke-width="5"/>
<path d="M93 84L264 80M292 88L327 89M111 76L239 72" stroke-width="3"/>
<path d="M84 49L310 61 313 76 272 65 106 63 124 67 97 71Z" fill="url(#metal)" stroke-width="3"/>
<path d="M48 127L68 96 339 87 357 103 349 135 76 155Z" stroke-width="6" fill="url(#azure)"/>
<path d="M59 101L120 97 100 117 110 153 73 156 52 139Z M300 90L338 87 354 100 348 138 318 139 325 108Z M56 295L103 311 117 334 65 328Z M305 315L346 310 353 324 320 346 278 341Z" stroke-width="6" fill="url(#metal)"/>
<path d="M135 116L82 126M226 110L330 112" stroke="ACCENT" stroke-width="4"/>
<use xlink:href="#eye" transform="translate(206 100) scale(.92)"/>
<use xlink:href="#stone" transform="translate(84 129) scale(.65)"/><use xlink:href="#stone" transform="translate(333 114) scale(.65)"/>
<use xlink:href="#flash" x="142" y="67"/><use xlink:href="#flash" x="251" y="139"/>
</g>"##;
// Ears, cheeks and filigree mirror each other. The gaze stays parallel.
const OWL: &str = r##"<defs>
<g id="wing" stroke-width="7">
 <path d="M201 91Q167 54 28 27L64 131Q14 192 68 265L42 288 107 302 87 333 157 323 201 379" stroke="LIGHT" stroke-width="14" fill="MID"/>
 <path d="M201 91Q167 54 28 27L64 131Q14 192 68 265L42 288 107 302 87 333 157 323 201 379" fill="url(#azure)"/>
 <path d="M45 46L137 100 68 102Z M88 82L149 80 196 113Z" fill="LIGHT" stroke="none"/>
 <path d="M54 64L153 123 83 173Z" fill="SHADOW" stroke-width="4"/>
 <path d="M200 165L126 143 Q46 197 97 265L63 284Q144 300 177 251L201 314" fill="url(#bone)"/>
 <path d="M80 210Q111 265 161 238L140 265 89 269 113 252" stroke="none" fill="#9282d2"/>
 <path d="M114 276L185 237 201 325 162 306 121 317 152 287Z" fill="MID" stroke-width="5"/>
 <path d="M156 290L181 262 196 281M169 324L199 302" stroke="LIGHT" stroke-width="5"/>
 <path d="M167 94L200 20 200 137Z" stroke-width="5" fill="url(#metal)"/>
 <circle cx="123" cy="174" r="79" fill="url(#metal)"/>
 <circle cx="123" cy="174" r="71" fill="#130d36" stroke="SHADOW" stroke-width="4"/>
</g>
<path id="brow" d="M200 155Q146 85 21 82Q48 120 97 121L73 134Q126 127 178 166L198 194Z" fill="url(#bone)" stroke-width="7"/>
</defs>
<use xlink:href="#wing"/><use xlink:href="#wing" transform="translate(400) scale(-1 1)"/>
<use xlink:href="#eye" transform="translate(123 174) scale(.97)"/><use xlink:href="#eye" transform="translate(277 174) scale(.97)"/>
<use xlink:href="#brow"/><use xlink:href="#brow" transform="translate(400) scale(-1 1)"/>
<path d="M168 208L200 178 232 208 200 278Z" fill="url(#metal)" stroke-width="7"/>
<path d="M201 189L225 210 201 263Z" fill="#ad593b" stroke="none"/>
<use xlink:href="#stone" transform="translate(200 116) scale(1.45)"/>
<use xlink:href="#flash" x="82" y="110"/><use xlink:href="#flash" x="336" y="231"/>
"##;

// A grinning bell poltergeist with a bent crown and a little brass clapper.
const WISP: &str = r##"
<defs>
 <path id="mist" d="M59 254C104 220 16 162 132 104C111 78 153 57 196 69C170 39 212 13 275 13Q240 38 276 79Q356 149 330 216Q337 271 374 269Q342 314 291 285C227 251 280 367 186 383Q206 326 133 344Q61 358 49 306Q73 318 108 293Q51 320 18 266Z"/>
</defs>
<use xlink:href="#mist" stroke="LIGHT" stroke-width="15"/>
<use xlink:href="#mist" fill="url(#azure)" stroke-width="8"/>
<path d="M53 279Q96 266 97 206Q179 314 313 198Q325 270 362 273Q314 274 283 238Q266 279 241 273Q273 324 197 368Q238 277 146 330Q119 330 80 335Q153 317 148 258Q98 312 53 279Z" fill="SHADOW" stroke="none"/>
<path d="M56 268Q99 247 85 191Q87 151 143 112Q97 134 100 206Q107 263 56 268 M213 73Q196 39 245 26Q218 57 253 89Z" fill="#efffff" stroke="none"/>
<g transform="rotate(10 204 178)">
<path d="M114 144L75 56 146 84 183 9 229 87 292 54 264 138Q201 101 114 144Z" stroke-width="7" fill="url(#metal)"/>
<path d="M109 126L91 71 142 108Z M173 80L183 26 209 88Z M272 74L231 109 261 121Z" stroke="none" fill="#975338"/>
<path d="M103 128Q187 77 279 122L271 143Q205 108 114 150Z" stroke-width="6" fill="url(#metal)"/>
<use xlink:href="#stone" transform="translate(189 112) scale(1.2)"/>
</g>
<path d="M98 187Q111 167 137 175L185 208Q140 247 110 218Z M313 142Q287 140 262 161L225 205Q270 237 295 202Z" fill="#120a3c" stroke-width="6"/>
<path d="M111 186L168 209Q147 229 119 206Z M298 156L242 202Q276 211 286 192Z" fill="ACCENT" stroke="none"/>
<path d="M108 223Q193 269 306 204Q281 294 219 297Q155 311 108 223Z" stroke-width="7" fill="#13052d"/>
<path d="M120 232L149 264 150 244 177 271 184 245 215 262 231 239 252 253 262 226 277 241 298 211Q185 262 120 232Z" fill="url(#bone)" stroke-width="4"/>
<path d="M162 285Q187 259 214 281Q228 258 262 280Q215 312 162 285Z" fill="#be80ff" stroke-width="5"/>
<path d="M163 314L207 329 261 300 209 342Z" fill="url(#metal)" stroke-width="4"/>
<circle cx="209" cy="336" r="18" fill="url(#metal)" stroke-width="5"/>
<path d="M201 335Q206 324 215 328" stroke="#fff" stroke-width="4"/>
<use xlink:href="#flash" transform="translate(209 100) scale(.94)"/><use xlink:href="#flash" x="86" y="244"/>
"##;

pub fn svg(id: &str, seed: u64) -> String {
    let kind = match id {
        "smell-like-pennies" => return include_str!("skull.svg").to_owned(),
        "megacook" | "hot-glue-prayer" | "teach-it-fear" | "beowulf" | "heros-journey" => 0,
        "rat-olympics" | "tax-evasion" | "boof-the-cache" | "coyotes-union-rep" => 1,
        "illegal" | "grendels-arm" | "raw-dog-syscalls" | "mead-hall" => 2,
        "catholic-guilt" | "solipsistic-types" => 3,
        "the-sock-eater" | "old-testament" | "grotesk-misconduct" | "lipogram"
        | "delete-everything" => 4,
        "owls" | "dactylic-hexameter" | "no-math-vibes" => 5,
        "chestertons-chainsaw" | "gregorian-chant" | "duck-duck-goosebumps" | "baptize-state" => 5,
        "ding-dong" | "bug-taxidermy" | "do-it-blindfolded" | "polish-the-turd"
        | "excommunicate" | "iambic-pentameter" => 6,
        _ => (seed % 7) as usize,
    };
    let body = match kind {
        3 => ANGEL,
        4 => MIMIC,
        5 => OWL,
        6 => WISP,
        _ => return familiars::svg(kind, seed >> 4),
    };
    let [light, mid, shadow, accent] = PAL[((seed >> 9) % PAL.len() as u64) as usize];
    let mut svg = String::from(TEMPLATE);
    // Place the satellites on an orbit specific to this card.
    let twist = (seed >> 19) % 41;
    let count = 5 + (seed >> 25) % 8;
    let stride = 360. / count as f32;
    for i in 0..count {
        let angle = twist as f32 + i as f32 * stride;
        let size = 0.3 + ((seed.rotate_left(i as u32 * 3) >> 59) as f32 / 64.);
        let jewel = if i % 3 == 0 { "stone" } else { "flash" };
        write!(svg, r##"<use xlink:href="#{jewel}" transform="translate(200 200) rotate({angle}) translate(0 -174) scale({size})"/>"##).unwrap();
    }
    let cant = ((seed >> 38) % 15) as i32 - 7;
    write!(
        svg,
        r##"<g transform="rotate({cant} 200 200)">{body}</g></svg>"##
    )
    .unwrap();
    svg.replace("LIGHT", light)
        .replace("MID", mid)
        .replace("SHADOW", shadow)
        .replace("ACCENT", accent)
        .replace("GAZE", &(((seed >> 46) % 17) as i32 - 8).to_string())
}
