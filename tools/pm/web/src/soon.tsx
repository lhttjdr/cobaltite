/** The page of a menu entry which is not built yet. */
export const Soon = ({ title }: { title: string }) => (
  <main className="page">
    <div className="title">
      <h1>{title}</h1>
    </div>
    <p>这一页正在做，还不能用。</p>
  </main>
);
