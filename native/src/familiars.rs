//! Each plate is drawn in a 400-point square. Paired features share a cut,
//! but the jewelry, markings and locks of hair can break the symmetry.
pub fn svg(kind: usize, seed: u64) -> String {
    let (glint, mid, low) = match seed % 4 {
        0 => ("#68f7ff", "#2c8fff", "#3a2ac5"),
        1 => ("#dfbfff", "#9961ff", "#4929be"),
        2 => ("#a3ffff", "#18bfff", "#1948cf"),
        _ => ("#a1caff", "#6267ff", "#6d25ce"),
    };
    let tilt = ((seed >> 4) % 15) as i32 - 7;
    let orbit = (seed >> 16) % 360;
    let spacing = 20 + (seed >> 28) % 40;
    let plate = match kind {
        0 => dragon(seed),
        1 => rat(seed),
        _ => bat(seed),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400" stroke="#100931" stroke-linejoin="round" stroke-linecap="round" stroke-width="5" fill="none">
<defs>
<linearGradient id="coat" x1="0" y1="0" x2=".32" y2="1">
<stop stop-color="#f7ffff"/><stop offset=".18" stop-color="{glint}"/><stop offset=".42" stop-color="{mid}"/><stop offset=".78" stop-color="{low}"/><stop offset="1" stop-color="#25145d"/>
</linearGradient>
<linearGradient id="silk" x1=".1" y1="0" x2=".84" y2="1">
<stop stop-color="#fafcff"/><stop offset=".24" stop-color="{glint}"/><stop offset=".47" stop-color="{mid}"/><stop offset=".52" stop-color="{low}"/><stop offset=".74" stop-color="{glint}"/><stop offset="1" stop-color="#7667ff"/>
</linearGradient>
<linearGradient id="pearl" x1=".42" y1="0" x2=".6" y2="1">
<stop stop-color="white"/><stop offset=".47" stop-color="#fffae5"/><stop offset=".5" stop-color="#d4daff"/><stop offset="1" stop-color="#9983f1"/>
</linearGradient>
<linearGradient id="gold" x1="0" y1=".1" x2=".37" y2="1">
<stop stop-color="#fffde1"/><stop offset=".35" stop-color="#ffdc73"/><stop offset=".51" stop-color="#ba7134"/><stop offset=".72" stop-color="#ffe882"/><stop offset="1" stop-color="#ffffdf"/>
</linearGradient>
<linearGradient id="iris" x1=".4" y1="0" x2=".55" y2="1">
<stop stop-color="{low}"/><stop offset=".42" stop-color="{mid}"/><stop offset=".73" stop-color="{glint}"/><stop offset="1" stop-color="white"/>
</linearGradient>
</defs>
<g transform="rotate({orbit} 200 200)" stroke-width="2">
 <circle cx="200" cy="200" r="171" stroke="{glint}" stroke-dasharray="2 {spacing} 8 4"/>
 <circle cx="200" cy="29" r="8" fill="url(#gold)"/>
 <path d="M13 200 29 195 45 200 29 205Z M362 200 371 195 381 200 371 205Z" fill="url(#pearl)"/>
</g>
<g transform="rotate({tilt} 200 200)">{plate}</g></svg>"##
    )
}

// A pale keyline around the perimeter keeps dark tips legible against the app.
fn cut(d: &str) -> String {
    format!(
        r##"<path stroke="#c5ecff" stroke-width="14" d="{d}"/><path fill="url(#coat)" stroke-width="8" d="{d}"/>"##
    )
}

fn pair(left: &str) -> String {
    format!(r##"{left}<g transform="translate(400 0) scale(-1 1)">{left}</g>"##)
}

fn gem(x: i32, y: i32, size: f32) -> String {
    format!(
        r##"<g transform="translate({x} {y}) scale({size})">
<path fill="url(#gold)" d="M0-32 23 0 0 32-23 0Z"/>
<path stroke="none" fill="#251454" d="M0-23 15 0 0 22-15 0Z"/>
<path stroke="none" fill="url(#iris)" d="M0-17 11 0 0 17-11 0Z"/>
<path stroke="none" fill="white" d="M0-17-2 0-11 0Z"/>
</g>"##
    )
}

fn eye(x: i32, y: i32, angle: i32, size: f32, slit: bool) -> String {
    let pupil = if slit {
        "M0-21Q16 0 0 22Q-15 0 0-21"
    } else {
        "M0-19A14 18 0 1 0 0 17A14 18 0 1 0 0-19"
    };
    format!(
        r##"<g transform="translate({x} {y}) rotate({angle}) scale({size})">
<path fill="#100931" d="M-45-15Q-19-36 4-30Q33-26 42 2Q17 36-15 25Q-35 19-45-15Z"/>
<path fill="url(#pearl)" stroke="none" d="M-37-10Q-27-27-1-23Q25-20 35 2Q-15 44-37-10Z"/>
<ellipse fill="url(#iris)" rx="23" ry="24" stroke-width="4"/>
<path fill="#100931" stroke="none" d="{pupil}"/>
<g fill="white" stroke="none"><circle cx="-10" cy="-11" r="7"/><circle cx="10" cy="9" r="3.5"/>
<path d="M-16 9Q-8 20 5 17Q-9 25-16 9"/></g></g>"##
    )
}

fn dragon(seed: u64) -> String {
    let outline = cut(
        "M200 73Q171 59 134 93Q75 80 61 22Q35 90 95 132Q46 139 21 106Q17 163 73 193L30 180Q38 222 79 234Q47 247 27 231Q19 280 83 286L59 306Q87 328 128 314Q113 350 143 363L144 341Q175 377 200 380Q225 377 256 341L257 363Q287 350 272 314Q313 328 341 306L317 286Q381 280 373 231Q353 247 321 234Q362 222 370 180L327 193Q383 163 379 106Q354 139 305 132Q365 90 339 22Q325 80 266 93Q229 59 200 73Z",
    );
    let horns = if seed & 4 == 0 {
        r##"<path fill="url(#gold)" d="M72 110 92 76 107 83 86 123Z"/><path stroke="#fffae7" stroke-width="3" d="M80 109 87 98"/>"##
    } else {
        r##"<path fill="url(#pearl)" d="M113 111Q87 67 121 34Q115 76 148 87Z"/><path fill="#6653cf" stroke="none" d="M117 96Q106 74 116 59L121 79 133 86Z"/>"##
    };
    let mane = pair(&format!(
        r##"
<path fill="url(#pearl)" d="M120 144Q34 109 61 22Q71 81 153 95L136 139Z"/>
<path stroke="none" fill="#7861d5" d="M59 48Q67 100 129 103L115 128Q61 100 59 48"/>
<path stroke="white" stroke-width="4" d="M77 76Q88 94 116 98"/>
<path stroke-width="3" d="M67 93 74 83M95 117 108 97"/>{horns}
<path fill="url(#silk)" d="M124 124Q49 147 21 106Q29 170 109 192Q79 201 45 190Q73 233 121 226Q69 269 27 231Q38 296 125 271L67 306Q144 328 167 257Z"/>
<path fill="#211057" stroke="none" d="M39 137Q74 158 116 137L99 159 57 157 101 170 114 194Q95 174 71 167ZM50 257Q101 278 126 224L127 257Q81 281 50 257M94 303 134 277 125 297Z"/>
<path stroke="white" stroke-width="3" d="M48 134Q69 142 92 136M60 250Q76 251 87 245M94 293 111 285"/>
<path fill="#27175d" d="M163 177 92 126 104 189 83 179 104 230 87 219 114 257 105 277 148 293 157 259Z"/>
<path fill="url(#coat)" d="M199 73Q166 57 117 115L110 94Q81 150 121 186L98 172Q93 206 129 226L100 215Q107 246 153 261L200 274"/>
<path fill="#2f1a7e" stroke="none" d="M190 102 158 93 122 111 155 107 135 127 179 149 197 185 191 139 167 117Z"/>
<path stroke="url(#silk)" stroke-width="5" d="M110 191 134 211M119 234 144 245"/>
"##
    ));
    let eyes = pair(&format!(
        r##"{}
<path fill="url(#silk)" d="M195 161Q180 126 137 124Q105 123 88 99Q92 151 142 147L183 174Z"/>
<path stroke="white" stroke-width="4" d="M112 129Q144 131 160 142"/>
<path fill="#100931" stroke="none" d="M105 152 141 158 115 170ZM122 204 161 206 145 220Z"/>
<path fill="url(#pearl)" d="M126 281Q119 324 155 336L156 284Z"/>
"##,
        eye(148, 177, 21, 0.92, true)
    ));
    let jaw = pair(
        r##"<path fill="url(#pearl)" d="M152 291 165 317 174 299 188 316 200 293Z"/>
<path fill="url(#silk)" d="M196 273Q183 245 144 263Q111 277 87 258Q62 237 36 259Q62 251 81 268Q114 300 155 277L186 284Z"/>
<path fill="#130d3f" d="M147 267Q136 242 155 248Q174 254 169 270L154 257Z"/>
<path stroke="#ffffff" stroke-width="3" d="M97 270Q108 278 124 273M149 237 159 240"/>
<path stroke="#9082ff" stroke-width="3" d="M171 330 188 337M158 334 179 351"/>"##,
    );
    let crown = if seed & 8 == 0 {
        gem(200, 97, 1.15)
    } else {
        eye(200, 102, 0, 0.66, true)
    };
    format!(
        r##"{outline}{mane}
<path fill="#1a0b40" d="M123 275Q200 302 277 275Q258 322 200 342Q142 322 123 275Z"/>
{eyes}
<path fill="url(#coat)" d="M200 104 226 149 210 188 227 214Q279 218 277 266Q267 304 200 306Q133 304 123 266Q121 222 173 214L190 188 174 149Z"/>
<path fill="url(#silk)" stroke="none" d="M200 119 181 150 200 185 188 212 157 229 181 226 200 245 221 219 207 214 207 172 220 149Z"/>
<path d="M186 148 200 160 214 148M188 210 200 218 212 210M183 268 200 276 217 268M200 276V289"/>
<path fill="#d0ebff" stroke="none" d="M200 176 196 163 200 166 208 160ZM181 235 200 253 218 233 209 249 200 261Z"/>
{jaw}{crown}"##
    )
}

fn rat(seed: u64) -> String {
    let outline = cut(
        "M200 105Q155 89 134 130C122 32 16 47 19 131Q22 204 103 201L60 229 97 226 67 260 107 258 93 285 129 291Q131 339 183 361L200 379 217 361Q269 339 271 291L307 285 293 258 333 260 303 226 340 229 297 201C378 204 381 47 266 73Q251 80 245 129L241 131Z",
    );
    let ears = pair(
        r##"
<path fill="url(#silk)" d="M128 178Q137 73 75 72Q15 74 31 148Q45 203 110 187Z"/>
<path fill="#281456" d="M113 166Q130 88 71 89Q36 94 46 139Q51 177 100 176Z"/>
<path fill="url(#iris)" stroke="none" d="M54 135Q48 108 73 104Q101 100 108 140Q74 120 75 159Q57 153 54 135"/>
<path stroke="#ffffff" stroke-width="4" d="M39 110Q49 83 70 81"/>
<path fill="#251352" d="M168 131 91 118 108 182 86 173 104 202 75 219 108 215 82 251 124 242 107 276 157 291Z"/>
<path fill="url(#silk)" stroke="none" d="M108 136 142 155 121 163 117 185ZM92 245 131 206 125 228 149 243 138 273 119 274 129 248 147 235 115 239Z"/>
"##,
    );
    let crest = if seed & 4 == 0 {
        "M158 165 113 91 151 98 121 37 178 64 191 20 211 49 265 19 253 63 300 47 259 109 274 104 228 165Z"
    } else {
        "M158 165 108 105 148 112 103 68 158 78 150 29 194 63 255 19 241 53 306 35 267 86 298 83 228 165Z"
    };
    let side = pair(&format!(
        r##"
<path fill="#130b37" stroke="none" d="M98 162 174 145 196 194 159 252 115 221Z"/>
{}
<path fill="url(#silk)" d="M190 182Q177 145 93 143L126 170Q148 161 180 191Z"/>
<path stroke="#fcffff" stroke-width="3" d="M120 152 150 158"/>
<path fill="url(#pearl)" d="M105 255 130 260Q139 220 184 236L200 267 181 303Q123 305 105 255Z"/>
<path fill="#160a35" stroke="none" d="M122 268Q150 288 185 268L177 293 149 290Z"/>
<path stroke="#c9e9ff" stroke-width="9" d="M152 254Q96 227 23 222M151 264Q72 253 21 282M165 273Q91 276 53 326"/>
<path stroke-width="5" d="M152 254Q96 227 23 222M151 264Q72 253 21 282M165 273Q91 276 53 326"/>
<circle cx="165" cy="251" r="2" fill="#100931" stroke="none"/>
"##,
        eye(150, 193, 14, 0.94, false)
    ));
    let charm = if seed & 8 == 0 {
        gem(353, 194, 0.78)
    } else {
        r##"<path fill="url(#gold)" d="M355 168 335 194 348 194 341 219 369 185 355 185Z"/>"##
            .to_owned()
    };
    format!(
        r##"{outline}{ears}
<g transform="translate(72 128) rotate(-24)">
<path fill="url(#pearl)" d="M-18 13C-39 3-29-32 0-30C31-32 38 4 18 13L15 30H-14Z"/>
<path fill="#100931" stroke="none" d="M-20-6Q-11-11-3 0Q-5 12-17 7ZM20-6Q11-11 3 0Q5 12 17 7ZM0 5 5 15-5 15Z"/>
<path stroke-width="3" d="M-5 22V29M5 22V29"/></g>
<path stroke-width="15" d="M37 159Q10 174 34 189Q49 196 55 179M340 149Q386 148 371 170Q366 183 349 177M349 130Q386 119 376 145L368 152"/>
<path stroke="url(#gold)" stroke-width="8" d="M37 159Q10 174 34 189Q49 196 55 179M340 149Q386 148 371 170Q366 183 349 177M349 130Q386 119 376 145L368 152"/>
{charm}
<path stroke="#cef5ff" stroke-width="13" d="{crest}"/>
<path fill="url(#silk)" stroke-width="7" d="{crest}"/>
<path stroke="none" fill="#311270" d="M129 100 184 129 152 74 188 98 191 50 206 89 240 47 221 112 266 79 231 151 184 166Z"/>
<path stroke="none" fill="url(#iris)" d="M159 109 193 136 178 90 201 121 234 69 212 139 242 115 218 163 185 163Z"/>
<path stroke="white" stroke-width="4" d="M204 71 218 56M175 81 183 91M243 86 259 71"/>
<path fill="#120934" d="M123 244Q186 272 276 250Q269 340 205 354Q145 350 123 244Z"/>
<path fill="url(#coat)" d="M159 327Q174 300 193 318Q224 289 243 326Q201 373 159 327Z"/>
<path fill="url(#pearl)" d="M154 282 166 326 193 322 200 287 208 325 228 325 229 314 239 318 247 278Z"/>
{side}
<path fill="url(#coat)" d="M179 180 200 167 221 180 213 211 236 243 202 269 166 244 189 210Z"/>
<path fill="#11092e" d="M164 243Q158 217 200 220Q241 215 236 241Q228 263 200 268Q173 264 164 243Z"/>
<path fill="url(#iris)" stroke="none" d="M172 238Q180 221 221 230L205 233 196 243 186 237Z"/>
<path stroke="white" stroke-width="4" d="M181 233 193 231"/>
<path fill="none" stroke-width="16" d="M185 257C169 293 231 293 215 257"/>
<path stroke="url(#gold)" stroke-width="9" d="M185 257C169 293 231 293 215 257"/>
<path fill="url(#gold)" d="M108 141 116 127 132 152 116 157ZM132 140 145 131 153 158 140 160Z"/>
<path fill="url(#pearl)" stroke-width="3" d="M268 187 246 212 262 211 249 237 283 200 268 201Z"/>
"##
    )
}

fn bat(seed: u64) -> String {
    let outline = cut(
        "M200 107 166 98Q121 34 79 20Q56 83 91 154Q48 115 20 122Q59 167 20 279Q65 250 85 306Q115 280 140 328L163 326 200 376 237 326 260 328Q285 280 315 306Q335 250 380 279Q341 167 380 122Q352 115 309 154Q344 83 321 20Q279 34 234 98Z",
    );
    let extra = if seed & 4 == 0 {
        eye(116, 112, -15, 0.49, true)
    } else {
        gem(112, 106, 0.64)
    };
    let wings = pair(&format!(
        r##"
<path fill="#21124f" d="M21 125Q67 176 20 279Q65 250 85 306Q115 280 140 328L157 218Q80 116 21 125Z"/>
<path fill="url(#iris)" stroke="none" d="M48 144Q60 198 36 258L66 243 69 258 86 187ZM89 192 85 282 108 257 126 272 119 232Z"/>
<path fill="#431e9b" stroke="none" d="M48 246 63 179 76 206 63 232 69 219ZM93 257 96 210 109 236Z"/>
<path stroke="url(#silk)" stroke-width="6" d="M36 134Q72 146 117 207M78 171 78 252"/>
<path fill="url(#silk)" d="M130 212Q52 124 79 20Q153 58 179 141Z"/>
<path fill="#221056" d="M125 188Q77 127 89 50Q145 96 150 145Z"/>
<path fill="url(#iris)" stroke="none" d="M98 68 117 95 106 91 125 125 134 111 143 152 124 169 109 143 116 150 99 103Z"/>
<path fill="white" stroke="none" d="M81 38 87 43 78 85Z"/>
<path fill="url(#pearl)" d="M115 143 85 132 107 159 94 156 125 191 148 171Z"/>{extra}
"##
    ));
    let fangs = pair(
        r##"
<path fill="url(#pearl)" d="M122 239Q131 297 156 316L166 258 178 282 191 269 200 284 200 248Z"/>
<path fill="#fff" stroke="none" d="M133 257 141 263 149 296Z"/>
<path fill="url(#pearl)" d="M160 318 173 294 188 319 200 307 200 329Z"/>
<path fill="url(#silk)" d="M101 223Q104 267 142 278L128 246 166 259 200 251 200 229Z"/>
"##,
    );
    let eyes = pair(&format!(
        r##"
<path fill="#100931" d="M196 196Q156 134 88 161L113 183 94 193 122 198 109 211 139 212 155 233 184 223Z"/>
{}{}
<path fill="url(#silk)" d="M189 175 158 140 160 155 105 144 142 169 182 185Z"/>
<path fill="#ffffff" stroke="none" d="M135 154 156 160 165 171Z"/>
<path fill="#d4ebff" stroke="none" d="M114 219 139 227 148 241ZM158 231 171 229 163 241Z"/>
"##,
        eye(151, 199, 12, 0.96, true),
        eye(156, 129, 24, 0.52, false)
    ));
    let crest = if seed & 8 == 0 {
        r##"<path fill="url(#gold)" d="M164 109 145 65 177 82 200 43 223 82 255 65 236 109Z"/>"##
    } else {
        r##"<path fill="url(#pearl)" d="M165 111Q125 97 147 55Q153 88 200 82Q247 88 253 55Q275 97 235 111Z"/>"##
    };
    let oracle = eye(200, 119, 0, 0.86, true);
    let amulet = gem(200, 348, 1.);
    format!(
        r##"{outline}{wings}{crest}
<path fill="url(#coat)" d="M200 80Q147 87 122 147L92 158 112 224 80 214 111 268 94 264 151 312 200 350 249 312 306 264 289 268 320 214 288 224 308 158 278 147Q253 87 200 80Z"/>
<path fill="#100931" d="M118 235Q200 262 282 235Q263 324 200 344Q137 324 118 235Z"/>
<path fill="url(#iris)" stroke="none" d="M167 310Q180 287 200 305Q225 283 234 311L202 324Z"/>
{fangs}{eyes}
<path fill="url(#silk)" d="M200 152 216 175 211 195 234 212 225 245 200 264 175 245 166 212 189 195 184 175Z"/>
<path fill="#120835" d="M200 229Q159 207 180 238L200 252 220 238Q241 207 200 229Z"/>
<path stroke="#e6ffff" stroke-width="4" d="M200 176V204M190 215 200 220 210 215"/>
{oracle}{amulet}"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plate_and_palette_rasterizes_at_display_size() {
        for kind in 0..3 {
            for seed in 0..16 {
                let source = svg(kind, seed);
                let pixels = rune::image::svg_rgba_cover(source.as_bytes(), 160).unwrap();
                assert_eq!(pixels.len(), 160 * 160 * 4);
                assert_eq!(pixels[3], 0);
                assert!(pixels.chunks_exact(4).any(|p| p[3] == 255));
            }
        }
    }
}
