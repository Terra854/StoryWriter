/** An optional zero-based authored order shared by timeline, scene and review forms. */
/** Keep zero distinct from a blank field and let callers reject invalid input before saving. */
export function TimeOrderField({
  value,
  onChange,
  disabled = false,
  label = 'Order within year',
  placeholder = 'Unknown',
}: {
  value?: number | null;
  onChange: (order: number | null) => void;
  disabled?: boolean;
  label?: string;
  placeholder?: string;
}) {
  return (
    <label className="field">
      {label}
      <input
        type="number"
        min={0}
        max={2147483647}
        step={1}
        placeholder={placeholder}
        disabled={disabled}
        value={Number.isNaN(value) ? '' : (value ?? '')}
        onChange={({ target }) =>
          onChange(target.value === '' && !target.validity.badInput ? null : target.valueAsNumber)
        }
      />
    </label>
  );
}
