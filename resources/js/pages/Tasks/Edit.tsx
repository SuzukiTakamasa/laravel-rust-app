import { Form, Head, Link } from '@inertiajs/react';

type Task = {
    id: number;
    title: string;
    description: string | null;
};

export default function Edit({ task }: { task: Task }) {
    return (
        <>
            <Head title="タスクを編集" />
            <main className="mx-auto max-w-xl px-4 py-12 text-[#1b1b18]">
                <h1 className="mb-6 text-2xl font-semibold">タスクを編集</h1>

                <Form action={`/tasks/${task.id}`} method="put" className="flex flex-col gap-2">
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="title"
                                defaultValue={task.title}
                                className="rounded border border-black/20 px-3 py-2"
                            />
                            {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                            <textarea
                                name="description"
                                defaultValue={task.description ?? ''}
                                rows={4}
                                className="rounded border border-black/20 px-3 py-2"
                            />
                            {errors.description && <p className="text-sm text-red-600">{errors.description}</p>}
                            <div className="flex items-center justify-end gap-4">
                                <Link href="/tasks" className="text-sm text-[#706f6c]">
                                    キャンセル
                                </Link>
                                <button
                                    disabled={processing}
                                    className="rounded bg-[#F53003] px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                                >
                                    更新
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </main>
        </>
    );
}
