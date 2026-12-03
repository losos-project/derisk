import { useEffect, useState } from "react";
import { chromeRole, type ChromeRole } from "../bindings/agent.ts";
import { Palette } from "./Palette.tsx";
import { TopBar } from "./TopBar.tsx";
import { useAgentState } from "./useAgentState.ts";

export function Chrome() {
  const [role, setRole] = useState<ChromeRole | null>(null);
  const { state, error } = useAgentState();
  useEffect(() => {
    void chromeRole().then(setRole, () => setRole("panel"));
  }, []);
  if (role === "overlay") {
    return <Palette />;
  }
  return (
    <div className="st-shell" data-testid="smithay-tauri-shell" data-role="panel">
      <TopBar state={state} />
      {error !== null && state === null ? <span className="dt-error">{error}</span> : null}
    </div>
  );
}
