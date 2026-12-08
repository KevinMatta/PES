import { useEffect, useState } from 'react';
import type { Dispatch, SetStateAction } from 'react';

import { orReported } from '../http/or-reported';

export interface Resource<T> {
  readonly data: T;
  readonly loading: boolean;
  readonly setData: Dispatch<SetStateAction<T>>;
}

export function useResource<T>(load: (signal: AbortSignal) => Promise<T>, initial: T): Resource<T> {
  const [data, setData] = useState(initial);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const controller = new AbortController();
    void (async () => {
      const loaded = await orReported(load(controller.signal));
      if (controller.signal.aborted) {
        return;
      }
      if (loaded !== null) {
        setData(() => loaded);
      }
      setLoading(false);
    })();
    return () => {
      controller.abort();
    };
  }, [load]);

  return { data, loading, setData };
}
