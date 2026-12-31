# Technology stack

What a product is built with, by the part it is for. A product takes one entry
from each part it has, and most have only a few of these parts.

## Pages that only inform

- **Astro** (web): a site builder that sends plain HTML and adds JavaScript only to the parts of a page that need it. Fits when: a landing page, a marketing site, a blog or docs: mostly content, found through search, nobody signs in. https://astro.build
- **Hugo** (web): a static site generator in one program, with Markdown content and templates. Fits when: a large content site, and nobody wants a JavaScript toolchain to keep current. https://gohugo.io
- **WordPress** (web): the most used content system, with themes and plugins, hosted by you or for you. Fits when: people who do not code publish and change the pages themselves. https://wordpress.org

## Web apps

- **Next.js** (web): a React framework that renders pages on the server and holds the server code beside them. Fits when: the team knows React, public pages have to be found through search, and one project should be both front and back. https://nextjs.org
- **React with Vite** (web): React as a single-page app that Vite builds into static files, with its data from an API. Fits when: all of it is behind a sign-in, such as a dashboard or an admin side, so search and the first load matter little. https://vite.dev
- **Nuxt** (web): the same kind of framework for Vue: server rendering, routes by file, server code in the project. Fits when: the team knows Vue. https://nuxt.com
- **SvelteKit** (web): Svelte's framework for whole apps, with server rendering and server routes. Fits when: a small team wants less code to write than with React, and can do without its larger choice of libraries. https://svelte.dev/docs/kit
- **Angular** (web): Google's framework, with its router, forms and structure built in and prescribed. Fits when: many developers work on one large app and want one way to do each thing. https://angular.dev
- **Ruby on Rails** (web, service): one framework for pages, data, accounts, background jobs and email. Fits when: one or a few developers build a product around its data, and know Ruby or would rather learn it than assemble the parts. https://rubyonrails.org
- **Laravel** (web, service): the same in PHP, with queues, mail and sign-in included. Fits when: the team knows PHP, or it has to run on common shared hosting. https://laravel.com
- **Django** (web, service): the same in Python, with an admin side made from the data model. Fits when: the team knows Python, the product leans on Python's data or AI libraries, or staff need screens to manage data from the first day. https://www.djangoproject.com

## Phone apps

- **Expo** (mobile): a framework and build service around React Native: one TypeScript codebase for both stores, built and updated without keeping the native projects by hand. Fits when: both stores from one codebase, and the team knows React or TypeScript. https://expo.dev
- **React Native** (mobile): React components shown as the platform's own views; what Expo builds on, and usable without it. Fits when: screens are added to a native app that exists, or the native projects have to stay in your own hands. https://reactnative.dev
- **Flutter** (mobile): Google's toolkit: one Dart codebase that draws every pixel itself, the same on both platforms. Fits when: both stores from one codebase, a look of its own that has to match everywhere, and no React knowledge to build on. https://flutter.dev
- **Swift and SwiftUI** (mobile): Apple's language and interface framework for its own platforms. Fits when: the App Store only, or the app lives on what Apple's platforms offer first or only natively, such as widgets, the watch or health data. https://developer.apple.com/swiftui/
- **Kotlin and Jetpack Compose** (mobile): Android's language and interface toolkit. Fits when: Google Play only, or the app goes deep into the device or the system. https://developer.android.com/compose
- **Kotlin Multiplatform** (mobile): shares the logic, written in Kotlin, between an Android and an iOS app; each can keep its native interface. Fits when: both stores, each app has to feel made for its platform, and the team knows Kotlin. https://kotlinlang.org/multiplatform/
- **Capacitor** (mobile, web): puts a web app into a native shell, with plugins for the device's features. Fits when: the web app exists, and the store app is the same screens. https://capacitorjs.com
- **Progressive web app** (web, mobile): a web app people install from the browser, with no store. Fits when: no store listing is needed, and browsers offer the device features it uses. https://web.dev/explore/progressive-web-apps

## Desktop apps

- **Tauri** (desktop): a web interface in the system's own webview, with a core in Rust. Fits when: a small download and little memory matter. https://tauri.app
- **Electron** (desktop): a web interface with its own Chromium and Node.js packed in. Fits when: the team knows the web, and the same rendering on every system matters more than size. https://www.electronjs.org

## Games

- **Godot** (game): an open-source engine for 2D and 3D games. Fits when: a 2D or a smaller 3D game, and no license terms to keep an eye on. https://godotengine.org
- **Unity** (game): the most used engine for phone games and independent 3D games, with a large store of ready parts. Fits when: phones or consoles, and plugins for ads, purchases or services that exist for it first. https://unity.com

## Interface

- **Tailwind CSS** (web): styling by small classes in the markup, from one set of sizes and colors. Fits when: a design of your own, without a stylesheet to keep beside every component. https://tailwindcss.com
- **shadcn/ui** (web): accessible React components copied into the project as source, styled with Tailwind. Fits when: React and Tailwind, and the components should be yours to change. https://ui.shadcn.com
- **Material UI** (web): ready React components in Google's Material look. Fits when: an internal tool or an admin side, where a finished, even look matters more than one of your own. https://mui.com/material-ui/

## Forms and data in the client

- **Zod** (web, mobile, service): schemas in TypeScript that check data and give its type. Fits when: TypeScript, and one description should serve the form, the API's input and the types. https://zod.dev
- **React Hook Form** (web, mobile): form state for React with few re-renders, checked by a schema. Fits when: forms of more than a few fields, in React or React Native. https://react-hook-form.com
- **TanStack Query** (web, mobile): fetches server data in the client, keeps it and refreshes it. Fits when: a client app reads from an API and would else write its own loading, caching and retrying. https://tanstack.com/query

## A server of its own

- **Express** (service): the small, long-established server framework for Node.js. Fits when: an API in JavaScript or TypeScript by a team that knows it, with the structure left to you. https://expressjs.com
- **NestJS** (service): a Node.js framework with modules, dependency injection and one prescribed structure. Fits when: a larger backend in TypeScript that several developers keep in the same shape. https://nestjs.com
- **Hono** (service): a small server framework for JavaScript that runs alike on Node.js, Bun, Deno and edge platforms. Fits when: the API runs on an edge platform, or may move between runtimes. https://hono.dev
- **FastAPI** (service): a Python framework for APIs, with typed input and generated docs. Fits when: the backend is Python, for its data and AI libraries or because the team knows it. https://fastapi.tiangolo.com
- **Go** (service): a compiled language with an HTTP server in its standard library, shipped as one program. Fits when: a service has to carry much load on little memory, or be simple to deploy. https://go.dev
- **ASP.NET Core** (service, web): Microsoft's framework for web apps and APIs in C#. Fits when: the team or the organization works in .NET. https://dotnet.microsoft.com/apps/aspnet
- **Spring Boot** (service): the usual framework for services in Java or Kotlin. Fits when: the team or the organization works on the JVM. https://spring.io/projects/spring-boot

## Data

- **PostgreSQL**: an open-source relational database. Fits when: almost any product's own data: accounts, orders and whatever refers to something else, changed together or not at all. https://www.postgresql.org
- **SQLite**: a relational database in one file, inside the program that uses it. Fits when: data kept on the device, or a small app on one server. https://sqlite.org/whentouse.html
- **MongoDB**: a database of documents with no fixed columns. Fits when: each record stands by itself, shapes differ from one to the next, and few refer to each other. https://www.mongodb.com
- **Redis**: a store in memory for caches, queues and counters. Fits when: something measured asks for a cache, a queue or a rate limit; never the only place a write is kept. https://redis.io
- **Supabase** (web, mobile): hosted PostgreSQL with sign-in, file storage, live updates and an API made from the tables. Fits when: a small team wants a backend without writing one, on a database it can take elsewhere. https://supabase.com
- **Firebase** (mobile, web): Google's hosted backend: a document database that syncs live and works offline, sign-in, push and storage. Fits when: a phone app needs live sync or offline use soon, and being tied to its database is accepted. https://firebase.google.com
- **Drizzle ORM** (web, service): typed database access for TypeScript that stays close to SQL. Fits when: the team is at ease with SQL and wants types and migrations around it. https://orm.drizzle.team
- **Prisma** (web, service): database access for TypeScript from one schema file, with a generated client and migrations. Fits when: the team would rather work with objects than write SQL. https://www.prisma.io

## Where it runs

- **Vercel** (web): hosting made for Next.js and other front-end frameworks: a deploy for every push, previews, functions. Fits when: a front end or a Next.js app, with no server that has to stay running. https://vercel.com
- **Cloudflare Workers** (web, service): static files and small functions run close to users everywhere, with storage of its own. Fits when: a static site, or code that fits its runtime, which is not all of Node.js. https://workers.cloudflare.com
- **Render** (web, service): a managed platform that runs web services, workers, scheduled jobs and PostgreSQL from a repository. Fits when: a server has to stay running, for an API, jobs or open connections, and nobody wants to keep machines. https://render.com
- **Hetzner Cloud** (web, service): rented virtual servers. Fits when: someone can keep a server, and a fixed bill with no platform's limits is worth that work. https://www.hetzner.com/cloud
- **Coolify** (web, service): an open-source platform you install on your own server; it deploys from Git and runs databases beside the apps. Fits when: several small apps share one rented server and should still deploy by a push. https://coolify.io
- **AWS**: the largest cloud, with a service for every building block. Fits when: a requirement no platform meets, such as special compute or rules on where data lies, and someone to run it. https://aws.amazon.com

## Several things that ship

- **pnpm workspaces** (web, mobile, service): several apps and shared packages in one repository, linked without publishing. Fits when: a web app, an admin side and a phone app are all TypeScript and share types, checks or components. https://pnpm.io/workspaces
- **React Admin** (web): a framework for admin screens over an API: lists, forms, filters and roles. Fits when: staff have to manage data, and those screens should cost little beside the product. https://marmelab.com/react-admin/
- **Retool** (web): a hosted builder for internal screens over a database or an API. Fits when: staff tools are needed before anyone has time to build them, and a hosted tool may see the data. https://retool.com

## Reading

- **Choose Boring Technology**: Dan McKinley's essay on giving yourself a small budget for new technology. Fits when: a new tool tempts and a known one would do. https://mcfunley.com/choose-boring-technology
- **Rendering on the Web** (web): web.dev's comparison of pages built ahead, on the server and in the browser. Fits when: deciding which of the three each page needs. https://web.dev/articles/rendering-on-the-web
- **endoflife.date**: until when each version of a language, framework or database is supported. Fits when: checking a candidate's support window, and noting when a part has to be replaced. https://endoflife.date
