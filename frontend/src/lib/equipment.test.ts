import {describe, expect, it} from 'vitest';

import {calculateNextDue, isValidInterval, localIsoDate, MAX_INTERVAL_MONTHS} from './equipment';

describe('calculateNextDue', () => {
    const today = new Date(2024, 5, 15); // 2024-06-15

    it('returns undefined without interval', () => {
        expect(calculateNextDue('2024-03-01', '2020-01-01', undefined, today)).toBeUndefined();
    });

    it('returns undefined without base date', () => {
        expect(calculateNextDue(undefined, undefined, 6, today)).toBeUndefined();
    });

    it('uses the last entry if available', () => {
        expect(calculateNextDue('2024-03-01', '2020-01-01', 6, today)).toEqual({
            date: '2024-09-01',
            status: 'ok',
        });
    });

    it('falls back to the acquisition date', () => {
        expect(calculateNextDue(undefined, '2022-01-10', 24, today)).toEqual({
            date: '2024-01-10',
            status: 'overdue',
        });
    });

    it('detects soon due items', () => {
        expect(calculateNextDue('2024-01-01', undefined, 6, today)).toEqual({
            date: '2024-07-01',
            status: 'soon',
        });
    });

    it('is not overdue on the due date', () => {
        expect(calculateNextDue('2023-12-15', undefined, 6, today)?.status).toBe('soon');
    });

    it('clamps to the end of the month', () => {
        expect(calculateNextDue('2023-08-31', undefined, 6, today)?.date).toBe('2024-02-29');
    });

    it('ignores invalid dates', () => {
        expect(calculateNextDue('garbage', undefined, 6, today)).toBeUndefined();
    });
});

describe('calculateNextDue edge cases', () => {
    it('does not throw for huge intervals', () => {
        expect(calculateNextDue('2024-01-01', undefined, 12_000_000)).toBeUndefined();
    });
});

describe('isValidInterval', () => {
    it('accepts empty values', () => {
        expect(isValidInterval(null)).toBe(true);
        expect(isValidInterval(undefined)).toBe(true);
    });

    it('checks bounds', () => {
        expect(isValidInterval(1)).toBe(true);
        expect(isValidInterval(MAX_INTERVAL_MONTHS)).toBe(true);
        expect(isValidInterval(0)).toBe(false);
        expect(isValidInterval(MAX_INTERVAL_MONTHS + 1)).toBe(false);
        expect(isValidInterval(1.5)).toBe(false);
    });
});

describe('localIsoDate', () => {
    it('uses the local date', () => {
        expect(localIsoDate(new Date(2024, 0, 5, 0, 30))).toBe('2024-01-05');
        expect(localIsoDate(new Date(2024, 11, 31, 23, 59))).toBe('2024-12-31');
    });
});
