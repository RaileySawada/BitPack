import { Check, LoaderCircle, X } from "lucide-react";
import { formatSize } from "../../services/native";
import type { useJob } from "./useJob";
export function JobPanel({ job }: { job: ReturnType<typeof useJob> }) {
  if (job.message === "Ready") return null;
  return (
    <div
      className={`job-panel ${job.failed ? "job-failed" : ""}`}
      aria-live="polite"
    >
      <div className="job-symbol">
        {job.running ? (
          <LoaderCircle size={18} className="spin" />
        ) : job.failed ? (
          <X size={18} />
        ) : (
          <Check size={18} />
        )}
      </div>
      <div className="job-text">
        <strong>{job.message}</strong>
        {job.running && (
          <p>
            {formatSize(job.progress.processed)} processed /{" "}
            {job.progress.currentFile || "Preparing..."}
          </p>
        )}
      </div>
      {job.running && (
        <button disabled={job.cancelling} onClick={() => void job.cancel()}>
          {job.cancelling ? "Cancelling..." : "Cancel"}
        </button>
      )}
      {!job.running && (
        <button aria-label="Dismiss operation message" onClick={job.dismiss}>
          <X size={15} />
        </button>
      )}
    </div>
  );
}
