/** Inspect one schedule's verified copies. The author must review a fresh list before moving any. */
import { useState } from 'react';
import { backupSize, type DailyBackup } from './daily-backup';

/** The minimum applies to this review only. A blank choice keeps every copy. */
export function BackupStorage({ daily, disabled }: { daily: DailyBackup; disabled: boolean }) {
  const [minimum, setMinimum] = useState('');
  const [reviewed, setReviewed] = useState(false);
  const status = daily.current?.status;
  const saved = status?.schedule;
  if (!status || !saved) return null;
  const keep = minimum === '' ? null : Number(minimum);
  const valid = keep === null || (Number.isSafeInteger(keep) && keep >= 1);
  const review = reviewed && status.review?.minimum === keep ? status.review : null;
  const low =
    saved.last_bytes != null &&
    status.available_bytes != null &&
    status.available_bytes < saved.last_bytes;
  return (
    <div className="backup-storage">
      <p>
        Last copy held {backupSize(saved.last_bytes)} of saved content. Available space is{' '}
        {backupSize(status.available_bytes)}.
      </p>
      {low && (
        <p role="alert">
          There is less space available than the last copy required. Choose a larger drive or make
          space before the next backup.
        </p>
      )}
      {saved.schedule_id ? (
        <>
          <p>
            Keep all copies by default. To set older copies aside, choose how many recent verified
            copies to keep. This choice applies once.
          </p>
          <label>
            Minimum daily copies to keep
            <input
              type="number"
              min="1"
              step="1"
              value={minimum}
              disabled={disabled}
              placeholder="Keep all"
              aria-invalid={!valid}
              onChange={(event) => {
                setMinimum(event.target.value);
                setReviewed(false);
              }}
            />
          </label>
          {!valid && <p role="alert">Keep at least one verified daily copy.</p>}
          <button
            className="btn-ghost"
            type="button"
            disabled={disabled || !valid}
            onClick={() => {
              setReviewed(true);
              void daily.run({ action: 'preview_cleanup', minimum: keep });
            }}
          >
            Review backup storage
          </button>
          {review && (
            <div className="backup-review">
              <p>
                {review.verified} verified copies contain {backupSize(review.bytes)} of saved
                content. Only copies recorded by this schedule are included.
              </p>
              {review.protected > 0 && (
                <p>
                  {review.protected} unavailable or changed copies are protected and excluded from
                  this total.
                </p>
              )}
              {review.candidates.length > 0 && keep !== null ? (
                <>
                  <p>
                    The following copies will move to a new folder on the same drive. Up to{' '}
                    {backupSize(review.recoverable)} of saved content could be reclaimed if you
                    later remove those copies yourself. Moving them frees no space.
                  </p>
                  <ol aria-label="Daily copies to set aside">
                    {review.candidates.map((row) => (
                      <li key={row.name}>
                        {row.name} · {backupSize(row.bytes)}
                      </li>
                    ))}
                  </ol>
                  <div className="daily-actions">
                    <button
                      type="button"
                      className="btn-ghost"
                      disabled={disabled}
                      onClick={() => setReviewed(false)}
                    >
                      Cancel review
                    </button>
                    <button
                      type="button"
                      className="btn-primary"
                      disabled={disabled}
                      onClick={() => {
                        setReviewed(false);
                        void daily.run({
                          action: 'apply_cleanup',
                          minimum: keep,
                          token: review.token,
                        });
                      }}
                    >
                      Move reviewed copies aside
                    </button>
                  </div>
                </>
              ) : (
                <p>All verified copies will stay in place.</p>
              )}
            </div>
          )}
          {status.retired_folder && (
            <p role="status">
              Copies moved to <strong>{status.retired_folder}</strong>. You can restore each one
              from that folder. Nothing was deleted.
            </p>
          )}
        </>
      ) : (
        <p>
          Earlier copies are protected. Storage review starts with the next successful daily backup.
        </p>
      )}
    </div>
  );
}
