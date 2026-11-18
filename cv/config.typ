// Botanical / agronomic green palette matching dianecenteno.engineer (AA contrast on white).
#let ink = rgb("#1B2420")
#let primary-color = rgb("#126A36")
#let accent-color = rgb("#187940")
#let highlight-color = rgb("#239345")
#let muted-color = rgb("#4A5950")

#let month-names = (
  "Enero",
  "Febrero",
  "Marzo",
  "Abril",
  "Mayo",
  "Junio",
  "Julio",
  "Agosto",
  "Setiembre",
  "Octubre",
  "Noviembre",
  "Diciembre",
)

// Parses "DD-MM-YYYY" into (day, month, year) integers.
#let parse-dmy(s) = {
  let (d, m, y) = s.split("-").map(int)
  (day: d, month: m, year: y)
}

// Formats a (fechaInicio, fechaFin) pair in Peruvian Spanish:
// - Single day: "30 Julio 2018"
// - Two days in same month (not full month): "29 - 30 Noviembre 2017"
// - Same month full span: "Enero 2020"
// - Multi-month same year: "Agosto - Setiembre 2023"
// - Cross-year: "Noviembre 2022 - Enero 2023"
#let format-date-range(start-str, end-str) = {
  let s = parse-dmy(start-str)
  let e = parse-dmy(end-str)
  let s-month = month-names.at(s.month - 1)
  let e-month = month-names.at(e.month - 1)

  if s.year == e.year and s.month == e.month {
    if s.day == e.day {
      [#s.day #s-month #s.year]
    } else if s.day > 1 {
      [#s.day - #e.day #s-month #s.year]
    } else {
      [#s-month #s.year]
    }
  } else if s.year == e.year {
    [#s-month - #e-month #e.year]
  } else {
    [#s-month #s.year - #e-month #e.year]
  }
}

#let contact-link(dest, label) = link(
  dest,
  text(fill: primary-color, weight: "medium", size: 9.8pt, label),
)

// Renders botanical binomials in italics when present.
#let format-cv-description(desc) = {
  let target = "(Lactuca sativa)"
  if desc.contains(target) {
    let parts = desc.split(target)
    parts.at(0) + [(#emph[Lactuca sativa])] + parts.slice(1).join(target)
  } else {
    [#desc]
  }
}

// Experience entry with sticky header so a role title never orphans at page bottom.
#let experience-entry(role, institution, dates, location, description, software) = {
  block(
    above: 0.95em,
    below: 0.32em,
    sticky: true,
    breakable: false,
    grid(
      columns: (auto, auto, 1fr),
      column-gutter: 1.25em,
      align: (left + bottom, left + bottom, right + bottom),
      text(fill: primary-color, weight: "bold", size: 10pt)[#role | #institution],
      text(fill: accent-color, weight: "regular", size: 9.4pt)[#dates],
      text(fill: accent-color, weight: "regular", size: 9.4pt)[#location],
    ),
  )
  block(above: 0.28em, below: 0.9em)[
    #format-cv-description(description)
    #if software.len() > 0 [
      #text(weight: "bold")[Software:] #software.join(", ").
    ]
  ]
}
