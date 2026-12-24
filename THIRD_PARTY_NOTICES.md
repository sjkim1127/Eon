# Third-Party Notices

Eon is licensed under the MIT License. Binary and source distributions of Eon
include the third-party components below, whose notices must be preserved.

## xalen-ephem and related crates (Apache-2.0; portions BSD-3-Clause and SOFA)

`eon-astro` depends on `xalen-ephem`, `xalen-coords`, `xalen-time`,
`xalen-houses`, `xalen-ayanamsa`, `xalen-stars` and `xalen-star-anchors`
0.7.0, licensed under the Apache License, Version 2.0
(<https://www.apache.org/licenses/LICENSE-2.0>). Their NOTICE file is
reproduced verbatim below.

```text
XALEN Ephemeris
Copyright 2024-2026 XALEN Technology Pvt Ltd

This product includes software developed at
XALEN Technology Pvt Ltd (https://vedika.io).

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

---

Third-Party Acknowledgments:

- VSOP87 planetary theory: P. Bretagnon, G. Francou (1987), Bureau des Longitudes
- ELP2000-82 lunar theory: M. Chapront-Touze, J. Chapront (1982), Bureau des Longitudes
- Pluto analytical theory: J. Meeus, based on Goffin/Steyaert fit to JPL DE200
- DE440 ephemeris data: NASA/JPL (Jet Propulsion Laboratory)
- IAU 2006 precession: N. Capitaine, P.T. Wallace, J. Chapront (2003)
- IAU 2000B nutation: D.D. McCarthy, G. Petit (IERS TN 32)
- Delta-T model: F.R. Stephenson, L.V. Morrison, C.Y. Hohenkerk (2016),
  Proc. R. Soc. A 472:20160404 and its electronic supplementary material
  (spline coefficients, Table S15), used under Creative Commons Attribution 4.0
  (https://creativecommons.org/licenses/by/4.0/); the original authors and
  source are credited here. The coefficient values are unchanged.
- Delta-T uncertainty envelope: formulas from NASA, "Uncertainty in Delta T"
  (F. Espenak, NASA/GSFC, https://eclipse.gsfc.nasa.gov/SEhelp/uncertainty2004.html;
  Morrison & Stephenson 2004, Huber 2000) and the error column of the U.S. Naval
  Observatory file historic_deltat.data (McCarthy & Babcock 1986,
  https://maia.usno.navy.mil/ser7/historic_deltat.data). The NASA page and the
  USNO file are U.S. Government material, not protected by copyright; the
  formulas are published mathematics.
- Fixed-star catalog: Hoffleit D., Warren Jr W.H., The Bright Star Catalogue,
  5th Revised Ed. (Preliminary Version), Astronomical Data Center,
  NSSDC/ADC (1991), distributed by CDS Strasbourg as catalogue V/50. The
  fixed-star list in xalen-stars (9,096 stars) is generated from it
  (identification, magnitudes, proper motions, positions).
- Fixed-star names and positions: IAU Catalog of Star Names (IAU-CSN),
  IAU Division C Working Group on Star Names (WGSN), used under
  Creative Commons Attribution; proper names, constellations and J2000
  positions of the named stars.
- Western fixed-star table (xalen-western): Gliese W., Jahreiss H.,
  Preliminary Version of the Third Catalogue of Nearby Stars (CNS3),
  Astron. Rechen-Institut Heidelberg (1991), CDS catalogue V/70A (magnitude and
  proper motion of Barnard's Star, Proxima Centauri and Wolf 359; position of
  Wolf 359); Harris W.E., A Catalog of Parameters for Globular Clusters in the
  Milky Way, Astron. J. 112, 1487 (1996), CDS catalogue VII/195 (position and
  magnitude of Omega Centauri).
- Hipparcos: The Hipparcos and Tycho Catalogues, (C) ESA 1997 (ESA SP-1200),
  CDS catalogue I/239, published under CC BY-NC 3.0 IGO (non-commercial).
  The Hipparcos-derived data is now only in the optional, unpublished
  crates/xalen-stars-hip-data crate (publish = false, its own non-commercial
  LICENSE). No published XALEN crate depends on it, and it is not part of the
  default star list.
- I-Ching (Yi King) text: James Legge, Sacred Books of the East Vol. XVI (1882), public domain.

NOTE ON COMMERCIAL SCOPE: the published crates carry no CC BY-NC data. The
only non-commercial star data in the repository is the Hipparcos-derived
catalogue in crates/xalen-stars-hip-data, which is unpublished and must not be
linked into a commercial build. The commercial-clean CI workflow checks that no
published crate depends on it.

---

ERFA (Essential Routines for Fundamental Astronomy) — BSD 3-Clause

The precession and frame-bias matrix numerics in crates/xalen-coords
(precession.rs: pfw06, fw2m, bi00, bp00, pmat06) are an independent Rust
port of the corresponding ERFA routines and are therefore additionally
distributed under the BSD 3-Clause License below.

  Copyright (C) 2013-2023, NumFOCUS Foundation.
  All rights reserved.

  Redistribution and use in source and binary forms, with or without
  modification, are permitted provided that the following conditions are met:

  1. Redistributions of source code must retain the above copyright notice,
     this list of conditions and the following disclaimer.
  2. Redistributions in binary form must reproduce the above copyright notice,
     this list of conditions and the following disclaimer in the documentation
     and/or other materials provided with the distribution.
  3. Neither the name of the Standards Of Fundamental Astronomy Board, the
     International Astronomical Union nor the names of its contributors may be
     used to endorse or promote products derived from this software without
     specific prior written permission.

  THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
  AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
  IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
  ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
  LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
  CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
  SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
  INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
  CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
  ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
  POSSIBILITY OF SUCH DAMAGE.

  ERFA upstream: https://github.com/liberfa/erfa

---

IAU SOFA (Standards of Fundamental Astronomy) — SOFA Software License

The IAU 2000B nutation routine in crates/xalen-coords (nutation.rs,
nutation_2000b) follows the SOFA routine nut00b in its series layout and in
its treatment of the out-of-phase terms, and
crates/xalen-coords/tests/sofa_reference_crossval.rs uses reference values
taken from the SOFA validation suite (t_sofa_c.c). In respect of that
material this software

  (i)  uses routines and computations derived from software provided by SOFA
       under license; and
  (ii) does not itself constitute software provided by and/or endorsed by
       SOFA.

How it is based upon and differs from the original SOFA software: the code is
written in Rust rather than C or Fortran; nutation_2000b takes Julian
centuries TT from J2000.0 as a single argument instead of a two-part Julian
Date; it returns a NutationResult struct (nutation in longitude and in
obliquity, radians); and it is not an intact copy of any SOFA source file.
No routine name in this project uses the "iau" or "sofa" prefix.

SOFA requires the following conditions of its license to be reproduced intact
in any source distribution of a derived work:

     a) Your work shall be marked or carry a statement that it
        (i) uses routines and computations derived by you from
        software provided by SOFA under license to you; and
        (ii) does not itself constitute software provided by and/or
        endorsed by SOFA.

     b) The source code of your derived work must contain descriptions
        of how the derived work is based upon, contains and/or differs
        from the original SOFA software.

     c) The names of all routines in your derived work shall not
        include the prefix "iau" or "sofa" or trivial modifications
        thereof such as changes of case.

     d) The origin of the SOFA components of your derived work must
        not be misrepresented;  you must not claim that you wrote the
        original software, nor file a patent application for SOFA
        software or algorithms embedded in the SOFA software.

     e) These requirements must be reproduced intact in any source
        distribution and shall apply to anyone to whom you have
        granted a further right to modify the source code of your
        derived work.

  SOFA upstream: https://www.iausofa.org

---

Commercial licensing available at https://vedika.io/ephemeris
```

## vsop87 (MIT OR Apache-2.0)

`xalen-ephem` depends on the `vsop87` crate, Copyright (c) 2015-2016 Iban
Eguia, licensed under the MIT License or the Apache License, Version 2.0, at
your option.

## I Ching texts (`eon-iching`)

`crates/eon-iching/data/` embeds two public-domain texts:

- `zhouyi_zh.json`: the 周易 (judgments, line statements, 彖 and 象 commentaries).
  The classical text is in the public domain. The transcription comes from
  Chinese Wikisource (<https://zh.wikisource.org/wiki/周易>; site contributions
  are CC BY-SA), and the revision ids are recorded in the file's `meta`. It was
  compared with Project Gutenberg #25501, Kanripo KR1a0001 (CC BY-SA, comparison
  only; nothing was copied from it) and ichingshifa.
- `legge_1882_en.json`: James Legge, *The Yi King*, Sacred Books of the East
  vol. XVI (1882), public domain. The judgments and line statements were taken
  from the historical strings of `yigua-legge-1882` v0.2.0, whose own metadata
  (CC BY 4.0) is not included; the 彖 and 象 were extracted from the
  archive.org scan `sacredbooksofchi16conf`, with commentary notes removed and
  OCR errors corrected.

## GeoNames city data (CC BY 4.0)

`eon-core` embeds city names, coordinates, timezones and populations in
`crates/eon-core/data/` (`cities.tsv`, `city_index.tsv`, `admin1.tsv`,
`countries.tsv`). They are derived from the GeoNames geographical database
(<https://www.geonames.org>) dumps `cities15000`, `cities1000`, `KR`,
`admin1CodesASCII` and `countryInfo`, licensed under the Creative Commons
Attribution 4.0 License (<https://creativecommons.org/licenses/by/4.0/>).
`scripts/build_city_db.py` selects and reformats the rows; for the 72 cities
eon-core listed before, it keeps eon-core's own coordinates. Data © GeoNames
contributors.

## JPL DE441 (Pluto table)

`crates/eon-astro/data/pluto_de441.bin` is a Chebyshev fit of the heliocentric
position of the Pluto-system barycentre in the JPL planetary ephemeris DE441,
written by `scripts/gen_pluto_chebyshev.py`. It is derived numerical data, not
a copy of a JPL kernel. Credit: R. S. Park, W. M. Folkner, J. G. Williams and
D. H. Boggs, "The JPL Planetary and Lunar Ephemerides DE440 and DE441", *The
Astronomical Journal* 161:105, 2021,
<https://doi.org/10.3847/1538-3881/abd414>. The kernels are distributed by
NASA's Navigation and Ancillary Information Facility
(<https://naif.jpl.nasa.gov/naif/rules.html>).

## Astronomy Engine (MIT)

The horizon dip formula in `crates/eon-astro/src/riseset.rs` is a port of
`HorizonDipAngle` from Astronomy Engine
(<https://github.com/cosinekitty/astronomy>), and the event search follows the
same idea. The MIT License of Astronomy Engine:

```text
MIT License

Copyright (c) 2019-2025 Don Cross

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Saju classical tables (MIT and ISC)

`eon-saju` contains no code from these projects. Some 神煞 tables rest only or
mainly on what these permissively licensed implementations do (國印, 血刃, 十靈,
六秀, 披麻, 童子煞), and 胎息 and 小運 were checked against them, so their
notices are reproduced here.

- `shunshi-bazi-core` 0.2.0, Copyright (c) 2026 Shunshi.AI (MIT)
- `@soul-atelier/bazi` 0.11.0, Copyright (c) 2026 Soul Atelier (MIT)
- `lunar-python` 1.5.0, Copyright (c) 2020 6tail (MIT)
- `tyme4py` 1.5.3, Copyright (c) 2025 6tail (MIT)
- `bazi.js` 1.1.0, Copyright (c) 2025 Perry (ISC)

```text
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

```text
ISC License

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
```

## Almanac tables of 6tail (MIT)

`crates/eon-saju/src/almanac/tables.rs` holds data copied from two MIT projects:

- the 宜忌 day table (`DAY_TABOO`) and the activity names, from tyme4rs 1.5.3
  (`src/tyme/culture/mod.rs`), Copyright (c) 2024 6tail;
- the activity names, the 彭祖百忌 sayings, the 72-pentad names and the 吉/凶
  flags of the 28 mansions, after lunar-python 1.4.8, Copyright (c) 2020 6tail
  (sayings and pentad names also in tyme4rs).

```text
MIT License

Copyright (c) 2020 6tail
Copyright (c) 2024 6tail

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## chrono-tz and chrono-tz-build (MIT OR Apache-2.0)

`eon-tz` contains modified copies of the `chrono-tz` 0.10.4 runtime
(`crates/eon-tz/src/`) and of the `chrono-tz-build` 0.5.0 generator
(`crates/eon-tz/build.rs`); each file lists its modifications. Their licence
file, also kept as `crates/eon-tz/LICENSE-CHRONO-TZ`, is reproduced verbatim
below.

```text
Chrono-TZ is dual-licensed under the MIT License and Apache 2.0 Licence.
The licenses do not apply to files in the tzdb folder which are in the
public domain. parse-zoneinfo was forked from zoneinfo-parse, which
was originally created by Benjamin Sago under the MIT license.

Copyright (c) 2016-2024 Benjamin Sago & the chronotope maintainers

The MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright 2016 Djzin

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

## IANA Time Zone Database (public domain)

`eon-tz` compiles the tzdata files in `crates/eon-tz/tz/` (release 2026f,
rearguard form; <https://www.iana.org/time-zones>) into the binaries. The
database is in the public domain; see `crates/eon-tz/tz/LICENSE`.

## Panchanga and muhurta tables (MIT)

The Varjya and Amrit Kala offsets, the Durmuhurta and eighth-of-day tables, the
Choghadiya and samvatsara names, the Panchaka type labels and the Tarabala and
Chandrabala sets in `crates/eon-vedic/src/calc/` are traditional facts, taken
from and checked against these MIT-licensed projects. No code of theirs is
included.

- `jyotisha` (<https://github.com/jyotisham/jyotisha>, commit
  `9b3de9da0372b031431be782e308f0fd22153aea`)
- `panchang-ts` 5.5.0 (<https://github.com/ishankgupta95/panchang>)

Both are distributed under the MIT License, whose text is reproduced above for
the Saju classical tables.

## Zi Wei Dou Shu rules and test vectors (MIT)

`eon-zwds` contains no source code copied from these projects. The conditions of
the destiny patterns added to Eon's original set follow x-iztro, the limit layers
and school rules follow iztro and fortel-ziweidoushu, and the expected values in
`crates/eon-zwds/tests/fixtures` were produced by running them. Their notices are
reproduced here; the MIT License text is the one quoted above.

- `x-iztro` 0.10.0, Copyright (c) 2026 x-haose
- `iztro` 2.7.1, Copyright (c) Sylar Long
- `fortel-ziweidoushu` 1.3.4, Copyright (c) 2022 Airic Yu

## Eclipse test values (NASA)

The eclipse test vectors in `crates/eon-western/tests/feature/eclipses.rs` come
from the NASA catalogs of solar and lunar eclipses: "Eclipse Predictions by Fred
Espenak (NASA's GSFC)".

## Human Design line table and names (Apache-2.0)

The exaltation and detriment planets of the 384 lines
(`crates/eon-human-design/src/line_dignities.rs`), the gate names and the
channel names (`crates/eon-human-design/src/names.rs`) are transcribed from
[GatesOfHumanity](https://github.com/gbevin/GatesOfHumanity), commit
`89104d1a73ae346a9623fc6d6431fd95fbae5e9e`, Copyright 2022-2026 Geert Bevin,
licensed under the Apache License, Version 2.0
(<https://www.apache.org/licenses/LICENSE-2.0>). Eon changed the form (Rust
tables) and capitalized a leading "the" in names. The line fixing rule and the
signature of each type also follow that project; no code of it is included.

Its `NOTICE.txt` states, under third-party material:

> The names of the Incarnation Crosses, the channels, the gates and their
> hexagrams, as given in The Definitive Book of Human Design by Ra Uru Hu and
> Lynda Bunnell

and:

> The exaltations and detriments of the lines in
> src/test/resources/dignities.tsv are as given in The Complete Rave I'Ching by
> Ra Uru Hu. The tests only use them to check the ones in the code.

The Apache License covers that project's code and transcription. It does not
grant any right in those books or in other material of Ra Uru Hu or Jovian
Archive.

The table, the rule, the signatures and the names were checked against
[SharpAstrology.HumanDesign](https://github.com/CReizner/SharpAstrology.HumanDesign)
(MIT) and [pyhd](https://github.com/ppo/pyhd) (MIT). Nothing was copied from
them.
