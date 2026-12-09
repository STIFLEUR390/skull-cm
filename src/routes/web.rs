use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{files, locale, memberships, payment_procedures, schools, welcome};
use crate::http::middleware::resolve_school;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", schools::dashboard);
        route.post("/locale", locale::store);

        route.prefix("/admin").group(|route| {
            route.get("/schools", schools::index);
            route.get("/schools/create", schools::create);
            route.post("/schools", schools::store);
            route.get("/schools/{school}", schools::show);
            route.get("/schools/{school}/edit", schools::edit);
            route.patch("/schools/{school}", schools::update);
            route.delete("/schools/{school}", schools::destroy);
        });

        route
            .middleware(resolve_school)
            .prefix("/schools/{school}")
            .group(|route| {
                route.get("/payments", payment_procedures::show);
                route.post("/payments", payment_procedures::store);

                route.get("/members", memberships::index);
                route.post("/members", memberships::store);
                route.patch("/members/{membership}", memberships::update);
                route.delete("/members/{membership}", memberships::destroy);

                route.post("/files", files::store);
                route.get("/files/{kind}/{name}", files::show);
            });
    });

    route.fallback(async || laravel::abort(404));
}
