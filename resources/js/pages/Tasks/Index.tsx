import { Form, Head, Link, router, usePage } from '@inertiajs/react';

type Task = {
    id: number;
    title: string;
    description: string | null;
    completed: boolean;
};

export default function Index({ tasks }: { tasks: Task[] }) {
    const { flash } = usePage<{ flash?: { toast?: unknown } }>();
    const toast = typeof flash?.toast === 'string' ? flash.toast : null;

    return (
        <>
            <Head title="TODO" />
            <main className="mx-auto max-w-xl px-4 py-12 text-[#1b1b18]">
                <h1 className="mb-6 text-2xl font-semibold">TODO リスト</h1>

                {toast && <p className="mb-4 rounded bg-green-50 px-3 py-2 text-sm text-green-800">{toast}</p>}

                <Form action="/tasks" method="post" resetOnSuccess className="mb-8 flex flex-col gap-2">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="title"
                                placeholder="やること"
                                className="rounded border border-black/20 px-3 py-2"
                            />
                            {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                            <textarea
                                name="description"
                                placeholder="メモ (任意)"
                                rows={2}
                                className="rounded border border-black/20 px-3 py-2"
                            />
                            {errors.description && <p className="text-sm text-red-600">{errors.description}</p>}
                            <button
                                disabled={processing}
                                className="self-end rounded bg-[#F53003] px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                追加
                            </button>
                        </>
                    )}
                </Form>

                {tasks.length === 0 && <p className="text-sm text-[#706f6c]">タスクはまだありません。</p>}

                <ul className="flex flex-col gap-2">
                    {tasks.map((task) => (
                        <li key={task.id} className="flex items-start gap-3 rounded border border-black/10 px-3 py-2">
                            <input
                                type="checkbox"
                                checked={task.completed}
                                aria-label={`${task.title} を完了にする`}
                                className="mt-1.5"
                                onChange={() =>
                                    task.completed
                                        ? router.delete(`/tasks/${task.id}/completion`, { preserveScroll: true })
                                        : router.post(`/tasks/${task.id}/completion`, {}, { preserveScroll: true })
                                }
                            />
                            <div className="grow">
                                <p className={task.completed ? 'text-[#706f6c] line-through' : 'font-medium'}>
                                    {task.title}
                                </p>
                                {task.description && <p className="text-sm text-[#706f6c]">{task.description}</p>}
                            </div>
                            <Link href={`/tasks/${task.id}/edit`} className="text-sm text-blue-700">
                                編集
                            </Link>
                            <button
                                className="text-sm text-red-700"
                                onClick={() => {
                                    if (confirm('このタスクを削除しますか?')) {
                                        router.delete(`/tasks/${task.id}`, { preserveScroll: true });
                                    }
                                }}
                            >
                                削除
                            </button>
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
