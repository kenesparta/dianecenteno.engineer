#import "config.typ": primary-color

= Educación

#for item in json("/data/education.json") {
  block(above: 0.75em, below: 0.65em, breakable: false)[
    #text(fill: primary-color, weight: "bold", size: 10pt)[
      #item.institucion, #item.ubicacion - #item.anio
    ]
    #linebreak()
    #item.grado
  ]
}
