import { Search, X } from "lucide-react";

export function SearchBox({ label, value, onChange }: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className="search-box">
      <Search size={17} />
      <input type="search" value={value} onChange={(event) => onChange(event.target.value)}
        placeholder={label} aria-label={label} />
      {value && (
        <button aria-label="清除搜索" onClick={() => onChange("")}><X size={16} /></button>
      )}
    </div>
  );
}
