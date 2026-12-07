import { WORD_COUNTS, type WordCount } from "@/domain";
import { SegmentedControl, type SegmentOption } from "@/components/ui/SegmentedControl";

const OPTIONS: ReadonlyArray<SegmentOption<WordCount>> = WORD_COUNTS.map((words) => ({
  value: words,
  label: `${words} words`,
  data: { "data-words": String(words) },
}));

interface WordCountControlProps {
  value: WordCount;
  onChange: (value: WordCount) => void;
}

export function WordCountControl({ value, onChange }: WordCountControlProps) {
  return (
    <SegmentedControl
      label="Word count"
      dataRole="words"
      value={value}
      options={OPTIONS}
      onChange={onChange}
    />
  );
}
