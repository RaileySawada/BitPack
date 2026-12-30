import { useEffect, useRef } from "react";
import {
  native,
  nativeAvailable,
  type ShellRequest,
} from "../../services/native";

/** Wait for home initialization; consume an Explorer launch exactly once. */
export function useShellLaunch(
  ready: boolean,
  onLaunch: (request: ShellRequest) => Promise<void>,
  onError: (error: string) => void,
) {
  const request = useRef<Promise<ShellRequest | null> | null>(null);
  const handled = useRef(false);
  useEffect(() => {
    if (!nativeAvailable || !ready || handled.current) return;
    let active = true;
    // Cache the promise so React Strict Mode cannot consume native IPC twice.
    request.current ??= native.shellRequest();
    void request.current
      .then((launch) => {
        if (!active || handled.current) return;
        handled.current = true;
        if (launch)
          void onLaunch(launch).catch((reason: unknown) =>
            onError(String(reason)),
          );
      })
      .catch((reason: unknown) => {
        if (active) {
          handled.current = true;
          onError(String(reason));
        }
      });
    return () => {
      active = false;
    };
  }, [ready, onLaunch, onError]);
}
