# Law and standards

What the project has read of the law and the standards that apply to it in
Japan, and what follows for the design.

**Read this first.** This page is the result of research done on 2026-12-27
from public sources. It is not legal advice, it was not written or checked by
a lawyer, and laws change. Points marked *to confirm* were found in secondary
sources or are recent, and must be checked against the text of the law. The
primary sources are the e-Gov law search (<https://laws.e-gov.go.jp/>), the
Personal Information Protection Commission (<https://www.ppc.go.jp/>), the
Web Accessibility Infrastructure Committee (<https://waic.jp/>), the Digital
Agency's design system (<https://design.digital.go.jp/>) and the W3C
(<https://www.w3.org/TR/WCAG22/>).

## Web accessibility

| | |
|---|---|
| Standard in force | **JIS X 8341-3:2016**, identical to WCAG 2.0 and ISO/IEC 40500:2012 |
| Next edition | A revision aligned with WCAG 2.2 (ISO/IEC 40500:2025) is in preparation; not expected before the second half of 2027 (*to confirm*) |
| Advice for the meantime | WAIC: keep JIS X 8341-3:2016 level AA as the base, and name the criteria that WCAG 2.2 adds at A and AA as further goals. Criterion 4.1.1 is still tested for the JIS |
| Words for a claim | 準拠 (conformant), 一部準拠 (partially conformant), 配慮 (considered). Each needs a stated set of pages and a test by the WAIC method |
| Public bodies | The Ministry of Internal Affairs and Communications' operating guideline for public websites (みんなの公共サイト運用ガイドライン, 2024 edition) expects level AA |
| Guidance | The Digital Agency's accessibility guidebook says that automatic tools find only a part of the problems, two or three in ten |

For the design: the target and the way of speaking about it are in
[Accessibility](../design/accessibility.md) and
[ADR 0010](../adr/0010-accessibility-target.md). The Digital Agency's design
system was the model for the focus ring, the size of targets and the size of
text.

## Discrimination and reasonable accommodation

The Act for Eliminating Discrimination against Persons with Disabilities
(障害者差別解消法), as amended with effect from 1 April 2024, obliges private
businesses as well as public bodies to provide reasonable accommodation
(合理的配慮). Before, businesses only had to endeavour to.

For the design: an operator of a site is itself bound. A person who cannot
use the website must be able to reach the operator in another way, which is
why a contact that does not depend on the web is a condition of a public
site.

## The Barrier-Free Act

The Act on Promotion of Smooth Transportation, etc. of Elderly Persons,
Disabled Persons, etc. (バリアフリー法) gives municipalities two instruments
and residents a voice in them.

| Instrument | What it is |
|---|---|
| Master plan (移動等円滑化促進方針, Art. 24-2) | Which districts are to be made accessible, and in what direction |
| Basic concept (基本構想, Art. 25) | The concrete projects in a priority district |
| Council (協議会, Arts. 24-4 and 26) | Where residents, people with disabilities, operators and the administration work on these |
| Proposal by residents (Arts. 24-5 and 27) | Residents and others may propose that a plan be made or changed. The municipality must answer, and give reasons if it does not follow |

Few municipalities have used these. Of 1,741, 54 had a master plan and 338
a basic concept at the end of March 2026; 307 had named a desk for proposals,
and 19 had ever accepted one (*figures as our research reported them; to
confirm against the ministry's survey*).

For the design: this is the public process that the platform's second mode
serves. Observations that are dated, located and attributed are the evidence
that a proposal or a council needs. The platform helps to prepare such a
proposal; it does not replace the procedure.

Japan ratified the Convention on the Rights of Persons with Disabilities.
Its Articles 4(3), 9 and 21 are the ground for the first principle of the
[charter](../project/charter.md): people with disabilities take part in
decisions that concern them, the environment and information are made
accessible, and information is provided in accessible forms.

## Personal information

The Act on the Protection of Personal Information (個人情報保護法, APPI).

| Point | What we read | For the design |
|---|---|---|
| Who is bound | Any business operator handling personal information, including a non-profit or an association without legal personality | Whoever runs a public site is bound. A named operator is a condition of collecting data |
| Disability | Special care-required personal information (要配慮個人情報, Art. 2(3) and the Cabinet Order). Acquiring it needs the person's consent (Art. 20(2)) | The platform keeps no profile of disability ([ADR 0006](../adr/0006-context-not-profile.md)) |
| A leak | A leak of special care-required information must be reported to the Commission and to the person whatever the number of people (Art. 26): a first report within days, a full one within 30 days, or 60 when caused by an attack (*periods to confirm*) | Collect as little as possible; have a written procedure before going live |
| Processors | A provider who handles data for the operator must be supervised (Art. 25) | Hosting is chosen by the owner, with a contract |
| Abroad | Where data is kept or handled abroad, the person is told about the country (Art. 28 and the Commission's Q&A; *to confirm*) | Host in Japan unless decided otherwise |
| Rights of the person | Disclosure, correction, and under conditions the end of use (Arts. 33 to 35). No unconditional right to deletion | The platform promises more than the law: deletion reaches everything it controls |
| Masked data | Data from which names are removed is not thereby anonymously processed information (匿名加工情報), which has rules of its own | Say "privacy-masked", not "anonymous" |
| Photographs | A photograph in which a person can be recognised is personal information | Photographs wait |
| Amendment of 2026 | An amending act was passed in 2026 and comes into force in steps over two years. It is reported to add rules for children under 16, for biometric data and for processors, and administrative fines (*to confirm in full*) | A legal review before personal data is collected |

**Questions for a lawyer**

1. Is a context attached to an observation, such as "seen from a wheelchair",
   special care-required information when it is not linked to an account?
   When it is?
2. Does publishing observations under an open licence count as provision to
   third parties, and what consent does it need?
3. Which duties does the operator have when a helper enters an observation
   for another person?
4. What does the amendment of 2026 require of a small operator, and from
   which date?
5. Which age limit and which consent of a parent apply to an account?
6. What must the privacy notice say about hosting and about logs?
7. How long may logs of access be kept, and are they personal information in
   the hands of this operator?
8. What must a procedure for a leak contain for an operator of this size?

## Open data

| Source of rules | What it says |
|---|---|
| Public Data License 1.0 (公共データ利用規約 第1.0版) | The terms that the national government uses for its data; compatible with CC BY 4.0 |
| Standard open dataset for local governments | Defines the layouts, among them the list of public toilets. The program reads version 3 of that layout and its predecessor |
| Terms of the Geospatial Information Authority | Map tiles may be displayed with credit |
| Open Database License | Applies to OpenStreetMap. A derived database must be shared alike |

See [Data sources and licences](data-sources.md) for how the program keeps
these terms.
