#import "config.typ": experience-entry, format-date-range

= Experiencia Profesional

#let experiences = json("/data/experience.json").sorted(key: it => -it.id)

#for job in experiences {
  experience-entry(
    job.cargo,
    job.institucionCv,
    format-date-range(job.fechaInicio, job.fechaFin),
    job.ubicacionCv,
    job.descripcionCv,
    job.software,
  )
}
