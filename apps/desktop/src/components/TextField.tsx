// Form text controls — Modern Cordial.
// - Visible <label> always; no numbered indices.
// - Variants: `boxed` / `ruled` (default) share the rounded filled input on
//   surface-container-lowest with an outline-variant hairline; `code` uses the
//   mono face for invite codes.
// - TextareaField adds an optional `n / max` counter in the label row.
// - Error replaces the helper below the field with icon + text + aria-invalid;
//   aria-describedby links input, error/helper and counter.
// - Password variant keeps the labelled show/hide toggle (aria-pressed).

import {
  useId,
  useState,
  type InputHTMLAttributes,
  type Ref,
  type TextareaHTMLAttributes,
} from 'react';
import { Icon } from './Icon';

export type FieldVariant = 'ruled' | 'boxed' | 'code';

interface FieldMessageProps {
  inputId: string;
  error?: string | undefined;
  helperText?: string | undefined;
}

function FieldMessage({ inputId, error, helperText }: FieldMessageProps) {
  if (error) {
    return (
      <div className="field__meta">
        <p className="field__error" id={`${inputId}-error`}>
          <Icon name="circle-alert" size={16} />
          <span>{error}</span>
        </p>
      </div>
    );
  }
  if (helperText) {
    return (
      <div className="field__meta">
        <p className="field__helper" id={`${inputId}-helper`}>
          {helperText}
        </p>
      </div>
    );
  }
  return null;
}

function describedBy(
  inputId: string,
  error: string | undefined,
  helperText: string | undefined,
  hasCounter: boolean,
  extra: string | undefined,
): string | undefined {
  const ids: string[] = [];
  if (error) ids.push(`${inputId}-error`);
  else if (helperText) ids.push(`${inputId}-helper`);
  if (hasCounter) ids.push(`${inputId}-counter`);
  if (extra) ids.push(extra);
  return ids.length > 0 ? ids.join(' ') : undefined;
}

export interface TextFieldProps
  extends Omit<
    InputHTMLAttributes<HTMLInputElement>,
    'value' | 'onChange' | 'type' | 'id' | 'className' | 'aria-describedby' | 'onBlur' | 'ref'
  > {
  label: string;
  value: string;
  onChange: (value: string) => void;
  onBlur?: (value: string) => void;
  type?: 'text' | 'password' | 'url';
  id?: string | undefined;
  /** Text inputs share the rounded filled look; `code` switches to mono. */
  variant?: FieldVariant;
  error?: string | undefined;
  helperText?: string | undefined;
  /** Extra ids to append to aria-describedby (e.g. a follow-up link hint). */
  describedBy?: string | undefined;
  inputRef?: Ref<HTMLInputElement>;
  className?: string | undefined;
}

export function TextField({
  label,
  value,
  onChange,
  onBlur,
  type = 'text',
  variant = 'ruled',
  error,
  helperText,
  required = false,
  describedBy: extraDescribedBy,
  inputRef,
  className,
  id,
  ...rest
}: TextFieldProps) {
  const generatedId = useId();
  const inputId = id ?? `${generatedId}-input`;
  const [revealed, setRevealed] = useState(false);
  const isPassword = type === 'password';
  const resolvedType = isPassword && revealed ? 'text' : type;
  const hasError = Boolean(error);

  const classes = ['field', hasError ? 'field--error' : '', className ?? ''].filter(Boolean).join(' ');
  const controlClasses = [
    'field__control',
    variant === 'code' ? 'field__control--code' : '',
    isPassword ? 'field__control--trailing' : '',
  ]
    .filter(Boolean)
    .join(' ');
  const inputClasses = ['field__input', `field__input--${variant}`].filter(Boolean).join(' ');

  return (
    <div className={classes}>
      <div className="field__label-row">
        <label className="field__label" htmlFor={inputId}>
          <span>{label}</span>
        </label>
      </div>

      <div className={controlClasses}>
        <input
          {...rest}
          ref={inputRef}
          id={inputId}
          type={resolvedType}
          className={inputClasses}
          value={value}
          required={required || undefined}
          aria-invalid={hasError || undefined}
          aria-describedby={describedBy(inputId, error, helperText, false, extraDescribedBy)}
          onChange={(event) => onChange(event.target.value)}
          onBlur={() => onBlur?.(value)}
        />
        {isPassword ? (
          <button
            type="button"
            className="field__reveal"
            aria-label={revealed ? 'Hide password' : 'Show password'}
            aria-pressed={revealed}
            aria-controls={inputId}
            title={revealed ? 'Hide password' : 'Show password'}
            disabled={rest.disabled || rest.readOnly}
            onClick={() => setRevealed((current) => !current)}
          >
            <Icon name={revealed ? 'eye-off' : 'eye'} size={20} />
          </button>
        ) : null}
      </div>

      <FieldMessage inputId={inputId} error={error} helperText={helperText} />
    </div>
  );
}

export interface TextareaFieldProps
  extends Omit<
    TextareaHTMLAttributes<HTMLTextAreaElement>,
    'value' | 'onChange' | 'id' | 'className' | 'aria-describedby' | 'onBlur' | 'ref'
  > {
  label: string;
  value: string;
  onChange: (value: string) => void;
  onBlur?: (value: string) => void;
  id?: string | undefined;
  error?: string | undefined;
  helperText?: string | undefined;
  /** Shows "n / maxLength" in the label row with tabular numerals when maxLength is set. */
  showCounter?: boolean;
  describedBy?: string | undefined;
  textareaRef?: Ref<HTMLTextAreaElement>;
  className?: string | undefined;
}

export function TextareaField({
  label,
  value,
  onChange,
  onBlur,
  error,
  helperText,
  required = false,
  maxLength,
  showCounter,
  describedBy: extraDescribedBy,
  textareaRef,
  className,
  id,
  rows = 3,
  ...rest
}: TextareaFieldProps) {
  const generatedId = useId();
  const inputId = id ?? `${generatedId}-input`;
  const hasError = Boolean(error);
  const counterVisible = Boolean(maxLength) && (showCounter ?? true);
  const counter = counterVisible && maxLength ? `${value.length} / ${maxLength}` : undefined;

  const classes = ['field', hasError ? 'field--error' : '', className ?? ''].filter(Boolean).join(' ');

  return (
    <div className={classes}>
      <div className="field__label-row">
        <label className="field__label" htmlFor={inputId}>
          <span>{label}</span>
        </label>
        {counter ? (
          <span className="field__counter" id={`${inputId}-counter`}>
            {counter}
          </span>
        ) : null}
      </div>

      <div className="field__control">
        <textarea
          {...rest}
          ref={textareaRef}
          id={inputId}
          className="field__input field__textarea"
          value={value}
          rows={rows}
          maxLength={maxLength}
          required={required || undefined}
          aria-invalid={hasError || undefined}
          aria-describedby={describedBy(inputId, error, helperText, Boolean(counter), extraDescribedBy)}
          onChange={(event) => onChange(event.target.value)}
          onBlur={() => onBlur?.(value)}
        />
      </div>

      <FieldMessage inputId={inputId} error={error} helperText={helperText} />
    </div>
  );
}
