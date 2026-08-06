import { describe, expect, it } from 'vitest';
import { parseInvestorsCsv } from './manage-investors.js';

const ADDR = 'G' + 'A'.repeat(55);

describe('parseInvestorsCsv', () => {
  it('parses a standard CSV with header and blank lines', () => {
    const rows = parseInvestorsCsv(
      `address,accredited,limit
${ADDR},true,100000

${ADDR},false,50000
`,
    );
    expect(rows).toHaveLength(2);
    expect(rows[0]).toEqual({ address: ADDR, accredited: true, purchaseLimit: '100000' });
    expect(rows[1]).toEqual({ address: ADDR, accredited: false, purchaseLimit: '50000' });
  });

  it('defaults missing accredited/limit columns', () => {
    const rows = parseInvestorsCsv(`address,accredited,limit\n${ADDR}\n`);
    expect(rows[0]).toEqual({ address: ADDR, accredited: false, purchaseLimit: '0' });
  });

  it('throws on an invalid address', () => {
    expect(() => parseInvestorsCsv(`address,accredited,limit\nnot-an-address,true,0\n`)).toThrow(
      /Invalid CSV address/,
    );
  });

  it('throws on a negative purchase limit', () => {
    expect(() => parseInvestorsCsv(`address,accredited,limit\n${ADDR},true,-5\n`)).toThrow(
      /Invalid CSV purchase limit/,
    );
  });
});
