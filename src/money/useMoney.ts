import { useCallback, useEffect, useRef, useState } from "react";
import { api, onMoney, type Report } from "../api";

export interface Money { report: Report | null; loaded: boolean; choose: (month: string) => void }

/** What KeepTang wrote, for the month that was chosen, and again whenever it writes something new. */
export function useMoney(): Money {
  const [report, setReport] = useState<Report | null>(null);
  const [loaded, setLoaded] = useState(false);
  const month = useRef<string | null>(null);
  const load = useCallback(() => {
    void api.moneyReport(month.current).then((next) => {
      // What comes after nothing starts at its newest month.
      if (!next) month.current = null;
      setReport(next);
      setLoaded(true);
    });
  }, []);
  useEffect(() => {
    load();
    const stop = onMoney(load);
    return () => { void stop.then((off) => off()); };
  }, [load]);
  const choose = useCallback((next: string) => { month.current = next; load(); }, [load]);
  return { report, loaded, choose };
}
