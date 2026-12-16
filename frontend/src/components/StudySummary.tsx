import { useEffect, useState } from "react";
import { BookOpen, CalendarClock, CircleCheck, ListTodo } from "lucide-react";
import type { WorkspaceData } from "../types";

function greeting(hour: number) {
  if (hour < 6) return "夜深了";
  if (hour < 12) return "早上好";
  if (hour < 18) return "下午好";
  return "晚上好";
}

export function StudySummary({ data }: { data: WorkspaceData }) {
  const [today, setToday] = useState(() => new Date());
  useEffect(() => {
    const timer = window.setInterval(() => setToday(new Date()), 60_000);
    return () => window.clearInterval(timer);
  }, []);
  const metrics = [
    { label: "待完成", value: data.dashboard.pending, icon: ListTodo },
    { label: "三天内截止", value: data.dashboard.due_soon, icon: CalendarClock },
    { label: "近七天完成", value: data.completed.length, icon: CircleCheck },
    { label: "课程总数", value: data.dashboard.courses, icon: BookOpen },
  ];
  return (
    <section className="summary" aria-label="学习进度">
      <div className="greeting">
        <h2>{greeting(today.getHours())}</h2>
        <time>{today.toLocaleDateString("zh-CN", { month: "long", day: "numeric", weekday: "long" })}</time>
      </div>
      <dl>
        {metrics.map(({ label, value, icon: Icon }) => (
          <div key={label}>
            <dt><Icon size={16} />{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
