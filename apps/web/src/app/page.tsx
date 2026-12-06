"use client";

import { FormEvent, useState } from "react";
import Link from "next/link";
import { BrandHome } from "./_brand/brand-mark";

type Collection = { name: string; date: string; memories: number; palette: string; initials: string };

export default function HomePage() {
  const [collections, setCollections] = useState<Collection[]>([]);
  const [creating, setCreating] = useState(false);

  function createCollection(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const name = String(data.get("name") ?? "").trim();
    if (!name) return;
    setCollections((current) => [
      { name, date: "Today", memories: 0, palette: "new", initials: "You" },
      ...current,
    ]);
    setCreating(false);
  }

  return (
    <main className="oi-app">
      <header className="app-header">
        <BrandHome />
        <div className="header-actions">
          <Link className="account-link" href="/feed" prefetch={false}>Following</Link>
          <button className="icon-button search-button" type="button" aria-label="Search collections">⌕</button>
          <button className="icon-button filter-button" type="button" aria-label="Filter collections">☷</button>
          <Link className="profile-chip" href="/account" aria-label="Open your account">J</Link>
        </div>
      </header>

      <div className="app-body" id="home">
        <aside className="side-rail" aria-label="Main navigation">
          <button className="rail-button active" type="button" aria-label="Collections">▤</button>
          <button className="rail-button" type="button" aria-label="Friends">♧</button>
          <button className="rail-button" type="button" aria-label="Messages">◌</button>
          <button className="rail-button" type="button" aria-label="Explore">⌘</button>
          <button className="rail-add" type="button" aria-label="Create a collection" onClick={() => setCreating(true)}>+</button>
        </aside>

        <section className="collections-view" aria-labelledby="page-title">
          <div className="view-heading">
            <div>
              <p className="section-kicker">YOUR SHARED SPACE</p>
              <h1 id="page-title">Collections</h1>
              <p className="page-subtitle">Little moments, kept close.</p>
            </div>
            {collections.length > 0 && <button className="create-button" type="button" onClick={() => setCreating(true)}><span aria-hidden="true">+</span> New collection</button>}
          </div>

          {collections.length === 0 ? (
            <div className="welcome-state">
              <div className="welcome-art" aria-hidden="true">
                <div className="memory-card card-rear"><div className="art-landscape landscape-one" /></div>
                <div className="memory-card card-middle"><div className="art-landscape landscape-two" /></div>
                <div className="memory-card card-front"><div className="art-landscape landscape-three" /></div>
              </div>
              <h2>It starts with a collection</h2>
              <p>Create a space to share the memories you make together.</p>
              <button className="create-button welcome-cta" type="button" onClick={() => setCreating(true)}>Create your first collection <span aria-hidden="true">→</span></button>
            </div>
          ) : (
            <div className="collection-grid" aria-label="Your collections">
              {collections.map((collection) => (
                <article className="collection-card" key={`${collection.name}-${collection.date}`}>
                  <button className={`collection-art ${collection.palette}`} type="button" aria-label={`Open ${collection.name}`}>
                    <span className="art-sun" />
                    <span className="art-hill hill-back" />
                    <span className="art-hill hill-front" />
                    <span className="art-water" />
                    <span className="collection-count">{collection.memories} memories</span>
                    <span className="collection-plus" aria-hidden="true">+</span>
                  </button>
                  <div className="collection-meta">
                    <div><h2>{collection.name}</h2><p>{collection.date} <span>·</span> {collection.memories} memories</p></div>
                    <div className="collaborators" aria-label={`Collaborators: ${collection.initials}`}>{collection.initials}</div>
                  </div>
                </article>
              ))}
              <button className="add-collection-card" type="button" onClick={() => setCreating(true)}><span>+</span><b>Start a new collection</b></button>
            </div>
          )}
        </section>
      </div>

      <nav className="mobile-nav" aria-label="Main navigation">
        <button className="mobile-nav-active" type="button" aria-label="Collections">▤</button>
        <button type="button" aria-label="Friends">♧</button>
        <button className="mobile-nav-add" type="button" aria-label="Create a collection" onClick={() => setCreating(true)}>+</button>
        <button type="button" aria-label="Messages">◌</button>
        <button type="button" aria-label="Explore">⌘</button>
      </nav>

      {creating && <div className="dialog-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) setCreating(false); }}>
        <section className="create-dialog" role="dialog" aria-modal="true" aria-labelledby="dialog-title">
          <button className="dialog-close" type="button" aria-label="Close" onClick={() => setCreating(false)}>×</button>
          <p className="section-kicker">MAKE IT TOGETHER</p>
          <h2 id="dialog-title">A new collection</h2>
          <p>Give your shared memories a place to land.</p>
          <form onSubmit={createCollection}>
            <label htmlFor="collection-name">Collection name</label>
            <input id="collection-name" name="name" placeholder="e.g. Summer by the sea" maxLength={60} required autoFocus />
            <button className="create-button" type="submit">Create collection <span aria-hidden="true">→</span></button>
          </form>
        </section>
      </div>}
    </main>
  );
}
