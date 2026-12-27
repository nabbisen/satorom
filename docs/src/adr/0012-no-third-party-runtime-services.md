# ADR 0012: No third-party runtime services

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

A page that loads a font, a map, a script or a counter from another company tells that company who looked at which place, without the visitor's consent. Such services also change, cost money and end, and the platform is to outlive them. Under Japanese law a transfer of this kind can need notice to the visitor.

## Decision

A page of the platform makes **no request to a third party**.

- No fonts from elsewhere: the page uses the fonts of the device.
- No analytics, counters, embedded media, widgets or external login in this milestone.
- No embedded map. A position is shown as text, with a link to GSI Maps that the visitor may follow. The browser is told not to send the referring address.
- The program needs no service of a third party to run: no hosted database, queue, search or mail service is assumed. An operator can run everything on one machine in Japan.
- Sending mail, once accounts exist, is the one service that an operator will usually buy. It is chosen by the operator and named in the privacy notice.

## Consequences

- The privacy notice of a site is short and true.
- The site looks the same in ten years, and works offline in a demonstration.
- Without a counter, the platform knows less about its use. What it needs to know, it counts on the server without identifying anyone.
- A map inside the page needs tiles from somewhere. That is decided when the map is, with the terms of the Geospatial Information Authority and the option of serving tiles from the site itself.

## Look again when

A map view is designed, or an operator needs a function that cannot be run without a provider.
