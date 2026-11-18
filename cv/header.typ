#import "config.typ": primary-color, highlight-color, muted-color, contact-link

#let profile = json("/data/profile.json")

#block(below: 0.55em)[
  #text(font: "DM Serif Display", fill: primary-color, size: 22pt)[#profile.name]
  #v(3pt)
  #grid(
    columns: (auto, auto),
    column-gutter: 1.4em,
    contact-link("mailto:" + profile.email, profile.email),
    contact-link(profile.siteUrl, profile.domain),
  )
  #v(4pt)
  #line(length: 100%, stroke: 0.7pt + highlight-color.lighten(55%))
]

#block(
  below: 0.95em,
  stroke: (left: 2.4pt + highlight-color),
  inset: (left: 8pt, y: 1.5pt),
)[
  #profile.summaryCv
]
