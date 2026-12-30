title: Database Systems and Data Warehousing
description: Two database practicums covering relational design, SQL analysis, ETL, and OLTP and OLAP data warehousing.
slug: projects/database-management-systems
kind: project
tags: Academic, MySQL, SQLite, R, SQL, ETL
---

## Overview

These practicums were completed as part of my Master of Science in Computer Science studies at Northeastern University. Together, they cover relational database design, data loading, SQL analysis, stored procedures, data warehousing, ETL, and reporting.

## Bird Strikes on Aircraft Database Practicum

I built a relational database to analyze aircraft bird-strike incidents using an FAA dataset.

- Configured a MySQL database on a cloud platform.
- Designed a relational schema for flights, airports, conditions, and strikes.
- Defined primary and foreign keys to preserve relationships and data integrity.
- Cleansed and normalized CSV data in R before loading it into MySQL.
- Queried the database for the states with the most incidents, airlines with above-average incidents, and monthly strike trends.
- Created a MySQL stored procedure for inserting new strike records and handling related airport and condition entries.
- Used R to run queries, validate the stored procedure, and visualize monthly results.

## Pharmaceutical Sales Data Warehousing Practicum

I created both transactional and analytical databases for pharmaceutical sales data.

- Parsed XML files containing sales transactions and sales representative information with R.
- Designed a normalized SQLite OLTP database for products, sales representatives, customers, and transactions.
- Transformed the transactional data into a MySQL OLAP star schema.
- Implemented an ETL process to move data from SQLite into the analytical database.
- Designed fact tables and dimensions for analysis by product, sales representative, time, and region.
- Queried sales performance, including the top sales representatives by year and monthly sales trends.
- Used R to visualize monthly sales trends in a line graph.

## Skills demonstrated

- Relational and dimensional database design
- SQL querying and stored procedures
- Data cleansing, extraction, transformation, and loading
- OLTP and OLAP systems
- MySQL, SQLite, R, RStudio, XML, and R Notebooks

## Repository

[View the Database Management Systems project on GitHub](https://github.com/Kylefairbairn/database-management-systems)
