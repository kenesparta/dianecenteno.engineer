#import "config.typ": ink, primary-color, highlight-color

#let profile = json("/data/profile.json")

#set document(
  title: profile.name + " — CV",
  author: profile.name,
  keywords: profile.keywords,
)

#set page(
  paper: "a4",
  margin: (x: 36pt, y: 34pt),
  background: place(
    top,
    rect(
      width: 100%,
      height: 4.5pt,
      fill: gradient.linear(primary-color, highlight-color),
    ),
  ),
)

#set text(
  font: "Roboto",
  lang: "es",
  region: "PE",
  size: 9.5pt,
  fill: ink,
)

#set par(justify: true, leading: 0.56em, spacing: 0.85em)

#show heading.where(level: 1): it => block(width: 100%, above: 13pt, below: 8pt, sticky: true, {
  box(width: 3.5pt, height: 9.5pt, radius: 1.75pt, fill: highlight-color)
  h(6pt)
  text(font: "DM Serif Display", fill: primary-color, weight: "regular", size: 12.5pt, it.body)
  h(8pt)
  box(width: 1fr, move(dy: -3.5pt, line(length: 100%, stroke: 0.6pt + highlight-color.lighten(55%))))
})

#include "header.typ"
#include "experience.typ"
#include "education.typ"
