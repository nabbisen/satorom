# ADR 0002: HTML-first interface

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

The people whom the platform is for use screen readers, enlarged text, switches, old telephones and slow connections. An application that is built in the browser by a script fails in more ways for them than a page of HTML, and a platform about accessibility cannot afford that. The first function, reading what is known about a place, needs no interaction that HTML does not have.

## Decision

Every page is **rendered on the server as plain HTML** and works without any script.

- Navigation is by links, and narrowing a list is by a form that is sent with GET, so that every state has an address that can be shared and bookmarked.
- One stylesheet, written by hand, with design tokens. No framework for styles and none for components.
- A script may later improve a page that already works without it. It is never required.
- The server sends a content security policy that allows no script and no inline style, so that the rule cannot be broken by accident.

## Consequences

- The pages work with any browser and any assistive technology that handles HTML, and can be checked by reading the HTML.
- Pages are small. The whole interface is a few kilobytes and one request for the stylesheet.
- Interactions that people expect from applications, such as a map that is dragged or a form that checks as one types, need more thought: first the plain form, then the improvement.
- A map as a view will need a script. It will be an addition to pages that work without it, and it will get its own decision record.

## Look again when

Contributions need an interaction that cannot be made accessible in plain HTML. Then the exception is decided for that interaction alone.
