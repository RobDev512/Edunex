import { useEffect, useState } from "react";
import {
  getStorageStatus,
  type StorageStatus,
} from "../services/storage";

export type StorageState =
  | { phase: "loading" }
  | { phase: "ready"; status: StorageStatus }
  | { phase: "error" };

export function useStorageStatus(): StorageState {
  const [state, setState] = useState<StorageState>({
    phase: "loading",
  });

  useEffect(() => {
    let active = true;

    async function load() {
      try {
        const status = await getStorageStatus();

        if (!active) return;

        if (!status.available) {
          setState({ phase: "error" });
          return;
        }

        setState({
          phase: "ready",
          status,
        });
      } catch {
        if (active) {
          setState({ phase: "error" });
        }
      }
    }

    void load();

    return () => {
      active = false;
    };
  }, []);

  return state;
}
