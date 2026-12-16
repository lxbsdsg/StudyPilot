import { BellRing, CalendarClock } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { RepeatRule } from "../types";
import { repeatRuleLabels, toLocalInputValue } from "../lib/format";
import { Button, Field } from "./Primitives";

export function ReminderForm({
  onCreate,
}: {
  onCreate: (input: { title: string; remind_at: string; repeat_rule: RepeatRule }) => Promise<void>;
}) {
  const [title, setTitle] = useState("");
  const [time, setTime] = useState(() => toLocalInputValue());
  const [repeat, setRepeat] = useState<RepeatRule>("once");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError("");
    if (!title.trim()) {
      setError("请填写提醒内容");
      return;
    }
    if (!time) {
      setError("请选择提醒时间");
      return;
    }
    setBusy(true);
    try {
      await onCreate({ title: title.trim(), remind_at: time, repeat_rule: repeat });
      setTitle("");
      setTime(toLocalInputValue());
      setRepeat("once");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "提醒创建失败");
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="surface reminder-form">
      <header className="section-header">
        <h3>新建提醒</h3>
      </header>
      <form className="form-stack" onSubmit={submit}>
        <Field label="提醒内容">
          <input
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            placeholder="例如：复习 Unit 3 的听力练习"
            required
          />
        </Field>
        <Field label="提醒时间">
          <input
            type="datetime-local"
            value={time}
            onChange={(event) => setTime(event.target.value)}
            required
          />
        </Field>
        <Field label="重复方式">
          <select
            value={repeat}
            onChange={(event) => setRepeat(event.target.value as RepeatRule)}
          >
            {(Object.keys(repeatRuleLabels) as RepeatRule[]).map((rule) => (
              <option key={rule} value={rule}>
                {repeatRuleLabels[rule]}
              </option>
            ))}
          </select>
        </Field>
        <Button
          type="submit"
          variant="primary"
          icon={<BellRing size={16} />}
          disabled={busy}
        >
          {busy ? "正在创建…" : "创建提醒"}
        </Button>
        {error && <p className="form-error" role="alert">{error}</p>}
      </form>
      <p className="reminder-tip">
        <CalendarClock size={16} />
        在学习任务中可按截止时间设置倒计时提醒。
      </p>
    </section>
  );
}
