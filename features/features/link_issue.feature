Feature: Link an issue
  People allowed to write in a project link issues of their issue tracker to its draft features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Linking an issue
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    Then the answer contains:
      | issues               | https://rocket.atlassian.net/browse/RKT-12 |
      | issues' issue tracker | jira       |

  Scenario: An issue cannot be linked twice
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    And I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because the issue is already linked

  Scenario: Only draft features can be linked to issues
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot link issues
    Given I am signed in as Bob
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because the project is archived
