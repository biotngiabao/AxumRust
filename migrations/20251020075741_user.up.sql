-- Add up migration script here
create type user_role as enum ('admin', 'user');

create extension if not exists "uuid-ossp";

create table users (
    id uuid primary key default uuid_generate_v4(),
    username varchar(50) unique not null,
    email varchar(100) unique not null,
    password_hash varchar(255) not null,
    verified_token varchar(255),
    verified boolean default false,
    role user_role not null default 'user',
    created_at timestamp with time zone default now(),
    updated_at timestamp with time zone default now()
);

create index idx_users_username on users(email);
