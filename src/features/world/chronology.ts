/** Shared chronology for scenes, events, fact validity and viewpoint knowledge. */
type DatePart = number | null | undefined;

/** Zero is authored. An empty field deliberately carries no within-year evidence. */
export function validOrder(value: DatePart) {
  return value == null || (Number.isInteger(value) && value >= 0 && value <= 2147483647);
}

/** A year without an order retains the existing year-only label. */
export function orderedYear(year: DatePart, order: DatePart, unknown = 'Unknown') {
  if (year == null) return unknown;
  return order == null ? String(year) : year + ' · order ' + order;
}

/** Return true only when the available evidence proves a strict ordering. */
export function earlier(
  year: DatePart,
  order: DatePart,
  otherYear: DatePart,
  otherOrder: DatePart,
) {
  return (
    year != null &&
    otherYear != null &&
    (year < otherYear ||
      (year === otherYear && order != null && otherOrder != null && order < otherOrder))
  );
}

/** Explicit nulls allow a reviewed edit to remove either end of an interval. */
export interface FactTiming {
  valid_from: number | null;
  valid_from_order: number | null;
  valid_to: number | null;
  valid_to_order: number | null;
}

/** Validate optional boundaries together before offering any proposal or timing change. */
export function readFactTiming(data: InstanceType<typeof window.FormData>): FactTiming | string {
  const number = (name: string) => {
    const value = data.get(name);
    return value == null || value === '' ? null : Number(value);
  };
  const valid_from = number('from'),
    valid_to = number('to');
  const valid_from_order = number('fromOrder'),
    valid_to_order = number('toOrder');
  for (const [year, order] of [
    [valid_from, valid_from_order],
    [valid_to, valid_to_order],
  ] as const) {
    if (year != null && (!Number.isInteger(year) || year < -2147483648 || year > 2147483647))
      return 'Enter a whole year.';
    if (!validOrder(order)) return 'Enter a whole order from 0 to 2147483647.';
    if (year == null && order != null) return 'An order needs a corresponding year.';
  }
  if (earlier(valid_to, valid_to_order, valid_from, valid_from_order))
    return 'The end cannot come before the start.';
  return { valid_from, valid_from_order, valid_to, valid_to_order };
}
