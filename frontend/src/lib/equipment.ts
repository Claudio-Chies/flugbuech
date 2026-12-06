import {z} from 'zod';

/**
 * Schema of a maintenance entry (glider check or reserve repack) as returned by the API.
 */
export const SCHEMA_API_MAINTENANCE_ENTRY = z.object({
    id: z.number(),
    date: z.string(),
    description: z.string().optional(),
    hasReport: z.boolean(),
});

export type MaintenanceEntry = z.infer<typeof SCHEMA_API_MAINTENANCE_ENTRY>;

/**
 * Maximum size of an uploaded PDF report, must match the backend limit.
 */
export const MAX_REPORT_SIZE_BYTES = 5 * 1024 * 1024;

/**
 * Maximum maintenance interval in months, must match the backend limit.
 */
export const MAX_INTERVAL_MONTHS = 240;

/**
 * Return whether a maintenance interval entered in a form is valid. An empty interval (`null` or
 * `undefined`) is valid and disables due date tracking.
 */
export function isValidInterval(months: number | null | undefined): boolean {
    return (
        months === null ||
        months === undefined ||
        (Number.isInteger(months) && months >= 1 && months <= MAX_INTERVAL_MONTHS)
    );
}

/**
 * Return the local date as ISO date string (YYYY-mm-dd).
 */
export function localIsoDate(date: Date = new Date()): string {
    const year = date.getFullYear().toString().padStart(4, '0');
    const month = (date.getMonth() + 1).toString().padStart(2, '0');
    const day = date.getDate().toString().padStart(2, '0');
    return `${year}-${month}-${day}`;
}

/**
 * Number of days before the due date where an item is considered "due soon".
 */
export const DUE_SOON_DAYS = 30;

export type DueStatus = 'ok' | 'soon' | 'overdue';

export interface DueInfo {
    /**
     * Due date as ISO date string (YYYY-mm-dd).
     */
    readonly date: string;
    readonly status: DueStatus;
}

/**
 * Parse an ISO date string (YYYY-mm-dd) as UTC date.
 */
function parseIsoDate(value: string): Date | undefined {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/u.exec(value);
    if (match === null) {
        return undefined;
    }
    return new Date(Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])));
}

/**
 * Add months to a UTC date. If the day does not exist in the target month, the last day of that
 * month is used (e.g. Jan 31 + 1 month = Feb 28/29).
 */
function addMonths(date: Date, months: number): Date {
    const year = date.getUTCFullYear();
    const month = date.getUTCMonth() + months;
    const lastDayOfTargetMonth = new Date(Date.UTC(year, month + 1, 0)).getUTCDate();
    return new Date(Date.UTC(year, month, Math.min(date.getUTCDate(), lastDayOfTargetMonth)));
}

/**
 * Calculate when the next check / repack is due.
 *
 * The due date is based on the last maintenance entry. If there is none, the acquisition date is
 * used. If neither is known, or if no interval is set, `undefined` is returned.
 */
export function calculateNextDue(
    last: string | undefined,
    since: string | undefined,
    intervalMonths: number | undefined,
    today: Date = new Date(),
): DueInfo | undefined {
    if (intervalMonths === undefined) {
        return undefined;
    }
    const base = parseIsoDate(last ?? since ?? '');
    if (base === undefined) {
        return undefined;
    }
    const due = addMonths(base, intervalMonths);
    if (Number.isNaN(due.getTime())) {
        return undefined;
    }
    const todayUtc = Date.UTC(today.getFullYear(), today.getMonth(), today.getDate());
    const daysLeft = Math.round((due.getTime() - todayUtc) / (24 * 3600 * 1000));
    let status: DueStatus = 'ok';
    if (daysLeft < 0) {
        status = 'overdue';
    } else if (daysLeft <= DUE_SOON_DAYS) {
        status = 'soon';
    }
    return {date: due.toISOString().slice(0, 10), status};
}
