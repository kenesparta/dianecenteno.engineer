export interface ParsedDmy {
  readonly day: number;
  readonly month: number;
  readonly year: number;
  readonly isoDate: string;
}

const SHORT_MONTHS_ES: readonly string[] = [
  "Ene",
  "Feb",
  "Mar",
  "Abr",
  "May",
  "Jun",
  "Jul",
  "Ago",
  "Set",
  "Oct",
  "Nov",
  "Dic",
];

/**
 * Parses a "DD-MM-YYYY" string using pure calendar arithmetic so the result is
 * completely independent of the host OS timezone (e.g. America/Lima UTC-5).
 */
export function parseDmy(dateStr: string): ParsedDmy {
  const match = /^(\d{2})-(\d{2})-(\d{4})$/.exec(dateStr);
  if (!match) {
    throw new Error(`Invalid date format '${dateStr}'; expected DD-MM-YYYY`);
  }

  const day = Number(match[1]);
  const month = Number(match[2]);
  const year = Number(match[3]);

  if (month < 1 || month > 12) {
    throw new Error(`Month out of range in '${dateStr}'`);
  }
  const daysInMonth = new Date(Date.UTC(year, month, 0)).getUTCDate();
  if (day < 1 || day > daysInMonth) {
    throw new Error(`Day out of range in '${dateStr}'`);
  }

  const isoDate = `${match[3]}-${match[2]}-${match[1]}`;
  return { day, month, year, isoDate };
}

export interface FormattedDateRange {
  readonly label: string;
  readonly startIso: string;
  readonly endIso: string;
}

/**
 * Formats a start/end DD-MM-YYYY pair into concise Peruvian Spanish for cards:
 * - Same month & year: "Jul 2018" / "Set 2017"
 * - Different months, same year: "Ago - Set 2023"
 * - Different years: "Nov 2022 - Ene 2023"
 */
export function formatSpanishDateRange(startDateStr: string, endDateStr: string): FormattedDateRange {
  const start = parseDmy(startDateStr);
  const end = parseDmy(endDateStr);

  const startEpoch = Date.UTC(start.year, start.month - 1, start.day);
  const endEpoch = Date.UTC(end.year, end.month - 1, end.day);
  if (endEpoch < startEpoch) {
    throw new Error(`End date '${endDateStr}' precedes start date '${startDateStr}'`);
  }

  const startMonth = SHORT_MONTHS_ES[start.month - 1];
  const endMonth = SHORT_MONTHS_ES[end.month - 1];
  if (!startMonth || !endMonth) {
    throw new Error(`Unexpected month index for '${startDateStr}' - '${endDateStr}'`);
  }

  let label: string;
  if (start.year === end.year && start.month === end.month) {
    label = `${startMonth} ${start.year}`;
  } else if (start.year === end.year) {
    label = `${startMonth} - ${endMonth} ${end.year}`;
  } else {
    label = `${startMonth} ${start.year} - ${endMonth} ${end.year}`;
  }

  return {
    label,
    startIso: start.isoDate,
    endIso: end.isoDate,
  };
}
