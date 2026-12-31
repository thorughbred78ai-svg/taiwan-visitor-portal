# Visitor portal design / 旅客平台設計

Reference concepts (MIT only, no code copied): travel phrasebook/translator
projects, Taiwan TDX transport data, official Tourism Administration visitor
information. No integrated MIT visitor hub was found, so this is an original
integration: category switching + keyword/similar search + official links.

Categories: Transport, Language, Emergency, Payment, Arrival, Weather,
Explore (18 entries). Offline phrasebook zh/en/ja/ko (14 phrases).
Emergency numbers: 110/119/112/118/165/0800-011-765/1990.
Currency: user-supplied rate only, never a fabricated live quote.
Itinerary: browser localStorage only. No passport/payment data, no booking,
no payment processing. cannot_judge != safe/available/free.

GIS map: see docs/GIS-MAP.md (police/attractions/visitor centers/restaurants/MRT/bus/HSR/TRA/bike & vehicle rental/recommended, OSM ODbL, cannot_judge limits).
