use sea_orm::{ConnectionTrait, DatabaseConnection, FromQueryResult};
use sea_orm::sea_query::{Alias, Expr, Order, Query, SelectStatement};
use serde_json::Value;
use crate::exceptions::AppError;

pub struct DB;

impl DB {
    /// Membuat awal Fluent Query Builder layaknya DB::table('nama_tabel')
    pub fn table(name: &str) -> DbQueryBuilder {
        let mut select = Query::select();
        select.from(Alias::new(name)).expr(Expr::cust("*"));
        DbQueryBuilder { select }
    }
}

pub struct DbQueryBuilder {
    select: SelectStatement,
}

impl DbQueryBuilder {
    /// Mirip Laravel `->where('users_id', id)`
    pub fn filter<V: Into<sea_orm::Value>>(mut self, column: &str, value: V) -> Self {
        self.select.and_where(Expr::col(Alias::new(column)).eq(value));
        self
    }
    
    /// Mirip Laravel `->where('id', '>', 5)`
    pub fn filter_op<V: Into<sea_orm::Value>>(mut self, column: &str, operator: &str, value: V) -> Self {
        let col = Expr::col(Alias::new(column));
        let cond = match operator {
            "=" => col.eq(value),
            "!=" => col.ne(value),
            ">" => col.gt(value),
            ">=" => col.gte(value),
            "<" => col.lt(value),
            "<=" => col.lte(value),
            _ => col.eq(value), // Default fallback
        };
        self.select.and_where(cond);
        self
    }

    /// Mirip Laravel `->orderBy('id', 'desc')`
    pub fn order_by(mut self, column: &str, direction: &str) -> Self {
        let order = if direction.to_lowercase() == "desc" {
            Order::Desc
        } else {
            Order::Asc
        };
        self.select.order_by(Alias::new(column), order);
        self
    }

    /// Mirip Laravel `->first()` (Mengembalikan JSON Object tunggal atau Null)
    pub async fn first(self, db: &DatabaseConnection) -> Result<Option<Value>, AppError> {
        let mut sel = self.select;
        sel.limit(1);
        
        let backend = db.get_database_backend();
        let stmt = backend.build(&sel);
        
        let json_val = sea_orm::JsonValue::find_by_statement(stmt)
            .one(db)
            .await
            .map_err(AppError::Database)?;
            
        Ok(json_val)
    }

    /// Mirip Laravel `->get()` (Mengembalikan JSON Array)
    pub async fn get(self, db: &DatabaseConnection) -> Result<Vec<Value>, AppError> {
        let backend = db.get_database_backend();
        let stmt = backend.build(&self.select);
        
        let json_vals = sea_orm::JsonValue::find_by_statement(stmt)
            .all(db)
            .await
            .map_err(AppError::Database)?;
            
        Ok(json_vals)
    }

    /// Menghitung total data (mirip num_rows() di CodeIgniter atau count() di Laravel)
    pub async fn num_rows(self, db: &DatabaseConnection) -> Result<u64, AppError> {
        let mut count_select = self.select.clone();
        count_select.clear_selects();
        count_select.expr(sea_orm::sea_query::Func::count(Expr::cust("*")));
        
        let backend = db.get_database_backend();
        let stmt = backend.build(&count_select);
        
        let query_res = sea_orm::JsonValue::find_by_statement(stmt)
            .one(db)
            .await
            .map_err(AppError::Database)?;
            
        if let Some(val) = query_res {
            // Mengambil nilai pertama dari objek JSON (apapun nama kolom agregate-nya)
            if let Some(count_val) = val.as_object().and_then(|obj| obj.values().next()) {
                return Ok(count_val.as_u64().unwrap_or(0));
            }
        }
        
        Ok(0)
    }

    /// Alias untuk num_rows() agar lebih terasa seperti Laravel
    pub async fn count(self, db: &DatabaseConnection) -> Result<u64, AppError> {
        self.num_rows(db).await
    }

    /// Mengembalikan String raw SQL dari query yang terbentuk (untuk keperluan debugging)
    pub fn last_query(&self) -> String {
        // Menggunakan MysqlQueryBuilder secara default untuk pratinjau string (aman untuk MySQL/MariaDB)
        self.select.to_string(sea_orm::sea_query::MysqlQueryBuilder)
    }

    /// Alias untuk last_query() seperti toSql() di Laravel
    pub fn to_sql(&self) -> String {
        self.last_query()
    }
}
