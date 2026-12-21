// CopyField — invite-code stamp box: grouped Azeret Mono value in a selectable
// read-only field, a Copy stamp button, helper text, a visually hidden
// role="status" region ("Copied") and an explicit manual-copy fallback.

import { useEffect, useId, useRef, useState, type Ref } from 'react';
import { Button } from './Button';

export interface CopyFieldProps {
  label: string;
  /** Raw value written to the clipboard. */
  value: string;
  /** Display value (e.g. grouped in fours). Defaults to `value`. */
  displayValue?: string;
  helperText?: string;
  inputRef?: Ref<HTMLInputElement>;
}

/** Group a code in fours for readability: "ABCD2345" → "ABCD 2345". */
export function groupCode(raw: string): string {
  return raw.replace(/(.{4})/g, '$1 ').trim();
}

async function writeClipboard(text: string): Promise<boolean> {
  try {
    if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    /* fall through to the selection fallback */
  }
  return false;
}

export function CopyField({ label, value, displayValue, helperText, inputRef }: CopyFieldProps) {
  const generatedId = useId();
  const labelId = `${generatedId}-label`;
  const inputId = `${generatedId}-input`;
  const localRef = useRef<HTMLInputElement | null>(null);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, []);

  // A rotated code is a new value: clear the "Copied" stamp.
  useEffect(() => {
    setCopied(false);
    setError(null);
  }, [value]);

  function assignRef(node: HTMLInputElement | null): void {
    localRef.current = node;
    if (typeof inputRef === 'function') inputRef(node);
    else if (inputRef) (inputRef as { current: HTMLInputElement | null }).current = node;
  }

  function selectAll(): void {
    localRef.current?.focus({ preventScroll: true });
    localRef.current?.select();
  }

  async function handleCopy(): Promise<void> {
    setError(null);
    const ok = await writeClipboard(value);
    if (ok) {
      setCopied(true);
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
      timerRef.current = window.setTimeout(() => setCopied(false), 2000);
      return;
    }
    // Fallback: select the code and try the legacy copy command once.
    selectAll();
    let legacyOk = false;
    try {
      legacyOk = typeof document !== 'undefined' && document.execCommand('copy');
    } catch {
      legacyOk = false;
    }
    if (legacyOk) {
      setCopied(true);
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
      timerRef.current = window.setTimeout(() => setCopied(false), 2000);
      return;
    }
    setError("Couldn't copy. Select the code and copy it manually.");
  }

  return (
    <div className="copy-field">
      <span className="copy-field__label type-overline" id={labelId}>
        {label}
      </span>
      <div className="copy-field__row">
        <div className="copy-field__box">
          <input
            ref={assignRef}
            id={inputId}
            className="copy-field__value"
            value={displayValue ?? value}
            readOnly
            aria-labelledby={labelId}
            aria-describedby={helperText ? `${generatedId}-helper` : undefined}
            spellCheck={false}
            autoComplete="off"
            autoCapitalize="characters"
            onFocus={(event) => event.currentTarget.select()}
          />
        </div>
        <Button
          type="button"
          variant="secondary"
          size="md"
          iconLeft={copied ? 'check' : 'copy'}
          onClick={() => void handleCopy()}
        >
          {copied ? 'Copied' : 'Copy'}
        </Button>
      </div>
      <span className="visually-hidden" role="status" aria-live="polite" aria-atomic="true">
        {copied ? 'Copied' : ''}
      </span>
      {error ? (
        <p className="copy-field__error" role="alert">
          {error}
        </p>
      ) : null}
      {helperText ? (
        <p className="copy-field__helper" id={`${generatedId}-helper`}>
          {helperText}
        </p>
      ) : null}
    </div>
  );
}
