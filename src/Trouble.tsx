import * as api from "./api";
import type { Failure } from "./api";

export const Trouble = ({ failure }: { failure: Failure }) => (
  <div className="error" role="alert">
    <p>{api.explain(failure)}</p>
    <p className="detail">{failure.message}</p>
  </div>
);
