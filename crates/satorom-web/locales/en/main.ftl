# The words of the interface in English.
#
# Every catalog has exactly the same messages. Only numbers are filled in:
# text from outside, such as the name of a place, never passes through a
# message.

## The site

site-name = satorom
site-tagline = Accessibility information for our town, made together
skip-to-content = Skip to main content
nav-main-label = Site
nav-home = Home
nav-places = Places
nav-about = About
nav-sources = Data sources
nav-accessibility = Accessibility
nav-language-label = Language
external-link = {" "}(external site)
demo-banner-title = This is a demonstration
demo-banner-text = The municipalities, places and data shown here are all invented. They do not describe any real place.
footer-software = satorom is open-source software (Apache License 2.0).
footer-source-code = Source code

## Dates and values

date-full = { $day } { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
} { $year }
value-yes = Yes
value-no = No
value-count = { $count }
unit-mm = { $value } mm
unit-permille = { $value } per mille

## Kinds of place and attributes

kind-toilet = Public toilet
attribute-toilet-wheelchair_accessible = Toilet for wheelchair users
attribute-toilet-ostomate_facility = Facilities for ostomates
attribute-toilet-baby_care_facility = Baby care facilities (such as a changing table)
attribute-toilet-accessible_stall_count = Number of accessible toilets
attribute-toilet-all_gender_stall_count = Number of all-gender toilets

## How a statement was established

method-official_dataset = Data published by a public body
method-owner_statement = Statement by the manager of the facility
method-on_site = Seen on site
method-steward_check = Checked on site, following a set procedure

## The state of a piece of information

status-current = Current information
status-stale = May be out of date
status-disputed = Reports differ

## Home

home-title = Find accessibility information for your town
home-lead = Find what you need to know before going out, such as toilets that wheelchair users can use, together with the date of each piece of information and how it is known.
home-areas-title = Find by area
home-area-count = { $count ->
    [one] { $count } place
   *[other] { $count } places
}
home-all-places = See all places
home-no-data = There are no places to show yet.
home-what-title = What this site tells you
home-what-places = Accessibility information for each place, based on data that public bodies have published.
home-what-dates = The date of each piece of information, and how it is known.
home-what-unknown = What is not known yet. “No information” does not mean “no facility”.
home-trust-title = How to read the information
home-trust-text = This site does not give places a score. It shows who stated what, when, and how they knew it, as it is.
home-trust-link = More on how to read the information

## The list of places

places-title = Places
filter-title = Narrow the list
filter-area-label = Area
filter-area-all = All areas
filter-features-legend = Facilities
filter-features-hint = Only places that are reported to have every facility you select are shown.
filter-submit = Show places
filter-reset = Clear the conditions
results-title = Results
results-summary = { $from } to { $to } of { $total ->
    [one] { $total } place
   *[other] { $total } places
}
results-none = No place matches these conditions.
results-none-hint = Try fewer conditions, or another area.
results-beyond = There are no places on this page.
results-first-page = Go to the first page
pagination-label = Pages
pagination-previous = Previous page
pagination-next = Next page
pagination-position = Page { $page } of { $pages }
summary-none = No accessibility information yet

## One place

place-reading-label = Reading
place-name-ja-label = Name in Japanese
place-kind-label = Kind
place-area-label = Area
place-address-label = Address
place-whereabouts-label = Where to find it
place-position-label = Position
place-latitude-label = Latitude
place-longitude-label = Longitude
place-map-link = Open in GSI Maps
conditions-title = Accessibility information
conditions-intro = Each piece of information is shown with its date and with how it is known.
condition-status-label = State
condition-date-label = Date of the information
condition-methods-label = How it is known
condition-sources-label = Number of sources that say the same
status-stale-note = Information marked “May be out of date” has a date that lies a long time back. We recommend checking with the facility before you go.
status-disputed-note = Where information is marked “Reports differ”, some reports say otherwise. Until somebody checks, it is not known which is right.
differences-title = Other reports
difference-current = A report that differs from the current information
difference-earlier = An earlier report
unknown-title = Not known yet
unknown-intro = There is no information yet about the following. This does not mean that the facility is absent.
place-sources-title = Where this information comes from
place-back = Back to the list of places

## Sources

sources-title = Data sources
sources-intro = This site reads data that the following bodies have published, and shows it in another form. The content is as it was when published.
sources-none = No data has been read in yet.
source-publisher-label = Published by
source-license-label = License
source-as-of-label = Date of the data
source-places-label = Number of places based on this data
source-credit-label = Credit
source-page-link = Page where the data is published

## About

about-title = About this site
about-what-title = What satorom is
about-what-text = satorom is an open-source foundation on which residents, people with disabilities, community organizations, businesses and municipalities can build up the accessibility information of their town together.
about-stage-text = This version is the first stage. It shows open data that public bodies have published, with its source and its date. Reports by the people who use a place, and a way to carry proposals for improvement to those who can act on them, will be built next, together with the people concerned.
about-reading-title = How to read the information
about-reading-event = The state of a place changes. This site records reports, each with who stated it, on which day, and how they knew it, and shows what they say together. The date of data that a public body published is the date of that data. It does not mean that somebody looked at the place on that day.
about-reading-date = When the date of the information is old, the site says that it may be out of date.
about-reading-dispute = When reports differ, the site does not hide either of them. It says that they differ.
about-reading-unknown = Where nothing is known, the site says so. It does not mean that a facility is absent.
about-reading-score = Places get no score and no ranking, because what a person needs differs from person to person.
about-limits-title = What this site cannot do
about-limits-guarantee = The information shown does not guarantee the state of a place. Before an important outing, please check with the facility.
about-limits-emergency = For anything that needs urgent action, such as a hole in the road or a fallen object, do not use this site. Call the road emergency number (#9910) or contact the municipality.
about-privacy-title = Privacy
about-privacy-text = This site uses no cookies and does not track its visitors. This version has no user accounts and takes no contributions.
about-open-title = Open source
about-open-text = The program of satorom is public. Anyone can inspect it and take part in improving it.

## Accessibility

accessibility-title = Accessibility
accessibility-goal-title = What we aim for
accessibility-goal-text = This site aims to conform to JIS X 8341-3:2016 at level AA. In addition, it aims to meet the level A and level AA success criteria of WCAG 2.2.
accessibility-state-title = Where we are
accessibility-state-text = This site is under development. It has not yet been tested against JIS X 8341-3:2016 and makes no claim of conformance. Review by people with disabilities and testing by specialists are planned before any public launch.
accessibility-done-title = What the design takes care of
accessibility-done-script = Every page is built to work without JavaScript.
accessibility-done-keyboard = The site consists of links and forms only, so that it can be used with a keyboard alone.
accessibility-done-structure = Headings, landmarks and form labels are marked up so that assistive technology can convey them.
accessibility-done-zoom = The layout is a single column that stays readable with enlarged text and on a narrow screen.
accessibility-done-color = Information is not conveyed by color alone. A state is always written in words as well.
accessibility-known-title = Known issues
accessibility-known-ruby = On the Easy Japanese pages, some screen readers read the readings of kanji (furigana) twice.
accessibility-known-map = The map is a link to an external site (GSI Maps). There is no map inside this site. The position is also given by the address and a description.
accessibility-feedback-title = Feedback
accessibility-feedback-text = If something is hard to use, please tell us. Feedback is accepted on the source code page.

## Errors

error-not-found-title = Page not found
error-not-found-text = There is no page at this address. It may have moved or been removed.
error-bad-request-title = This address is not valid
error-bad-request-text = Part of the address could not be read. Please start again from the list of places.
error-unavailable-title = This page cannot be shown now
error-unavailable-text = Something went wrong on the server. Please try again in a little while.
error-home-link = Go to the home page
